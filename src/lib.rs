//! Linux guest diagnostics. No authority over the ChromeOS host.
use std::{env,fs,io,path::{Path,PathBuf},process::{Command,Stdio},thread,time::{Duration,Instant,SystemTime},collections::HashMap};
pub fn home()->PathBuf { env::var_os("HOME").map(PathBuf::from).unwrap_or_else(||PathBuf::from("/nonexistent")) }
fn text(p:impl AsRef<Path>)->String { fs::read_to_string(p).unwrap_or_default() }
pub fn human(n:u64)->String {
    let mut v=n as f64;
    for unit in ["B","KiB","MiB","GiB","TiB"] { if v<1024.0 || unit=="TiB" {return format!("{v:.1} {unit}");} v/=1024.0; }
    unreachable!()
}
pub fn environment()->String {
    let crostini=Path::new("/mnt/chromeos").exists() || Path::new("/opt/google/cros-containers").exists() || env::var_os("CROS_USER_ID_HASH").is_some();
    let os=text("/etc/os-release").lines().find_map(|l|l.strip_prefix("PRETTY_NAME=").map(|s|s.trim_matches('"').to_string())).unwrap_or_else(||"Linux desconocido".into());
    format!("{os} · {}\n{}\nÁmbito: entorno Linux actual; no representa necesariamente el hardware físico.",env::consts::ARCH,if crostini {"Crostini probable"} else {"Linux (Crostini no confirmado)"})
}
pub fn memory()->Option<(u64,u64)> {
    let src=text("/proc/meminfo");
    let data:HashMap<_,_>=src.lines().filter_map(|l|{let (k,v)=l.split_once(':')?; Some((k,v.split_whitespace().next()?.parse::<u64>().ok()?.saturating_mul(1024)))}).collect();
    let t=*data.get("MemTotal")?; let a=*data.get("MemAvailable").or_else(||data.get("MemFree"))?;
    Some((t,t.saturating_sub(a)))
}
fn ticks()->Option<(u64,u64)> {
    let src=text("/proc/stat");
    let a:Vec<u64>=src.lines().next()?.split_whitespace().skip(1).take(8).map(str::parse).collect::<Result<_,_>>().ok()?;
    if a.len()<5 {return None} Some((a.iter().sum(),a[3]+a[4]))
}
pub fn cpu()->Option<f64> {
    let (a,b)=ticks()?;thread::sleep(Duration::from_millis(300));let(c,d)=ticks()?;
    let delta=c.checked_sub(a)?; if delta==0{return None}
    Some((100.0*(1.0-d.saturating_sub(b) as f64/delta as f64)).clamp(0.,100.))
}
/// Executes a fixed executable with literal arguments (no shell). Two reader
/// threads drain stdout/stderr while retaining bounded data. Child gets a timeout.
pub fn run(program:&str,args:&[&str],seconds:u64)->String {
    use std::io::Read;
    fn drain(mut reader:impl Read)->Vec<u8> {
        let mut keep=Vec::new(); let mut buf=[0u8;8192];
        while let Ok(n)=reader.read(&mut buf) { if n==0{break} let take=n.min(300_000usize.saturating_sub(keep.len()));keep.extend_from_slice(&buf[..take]); }
        keep
    }
    let mut child=match Command::new(program).args(args).env("LC_ALL","C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn(){Ok(c)=>c,Err(e)=>return format!("No disponible: {program}: {e}")};
    let out=child.stdout.take().unwrap();let err=child.stderr.take().unwrap();
    let a=thread::spawn(move||drain(out));let b=thread::spawn(move||drain(err));
    let start=Instant::now();
    let result=loop {
        match child.try_wait(){Ok(Some(s))=>break format!("Estado: {s}"),Ok(None) if start.elapsed()<Duration::from_secs(seconds)=>thread::sleep(Duration::from_millis(100)),_=>{let _=child.kill();let _=child.wait();break "Tiempo agotado o error de proceso".to_string();}}
    };
    // A descendant might retain the pipe; do not block the GUI waiting for it.
    let deadline=Instant::now()+Duration::from_secs(1);
    while (!a.is_finished()||!b.is_finished()) && Instant::now()<deadline{thread::sleep(Duration::from_millis(20));}
    let output=if a.is_finished(){a.join().unwrap_or_default()}else{Vec::new()};
    let errors=if b.is_finished(){b.join().unwrap_or_default()}else{Vec::new()};
    format!("{result}\n{}\n{}",String::from_utf8_lossy(&output),String::from_utf8_lossy(&errors))
}
pub fn overview()->String {
    format!("{}\n\nCPU: {}\nRAM: {}\n\nAlmacenamiento del sistema de archivos de HOME:\n{}",environment(),cpu().map(|x|format!("{x:.1}%")).unwrap_or("No disponible".into()),memory().map(|(t,u)|format!("{} usados / {} visibles",human(u),human(t))).unwrap_or("No disponible".into()),run("df",&["-h","--",home().to_str().unwrap_or("/")],8))
}
pub fn processes()->String {
    let mut rows=Vec::new();let Ok(entries)=fs::read_dir("/proc")else{return "No se puede leer /proc".into()};
    for e in entries.flatten(){
        let name=e.file_name(); let Ok(pid)=name.to_string_lossy().parse::<u32>() else {continue};
        let status=text(e.path().join("status"));
        let name=status.lines().find_map(|l|l.strip_prefix("Name:")).unwrap_or("?").trim();
        let rss=status.lines().find_map(|l|l.strip_prefix("VmRSS:")).and_then(|v|v.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0);
        rows.push((rss,pid,name.to_string()));
    }
    rows.sort_unstable_by(|a,b|b.0.cmp(&a.0));
    let mut out=String::from("PID       RAM (RSS)       PROCESO\n");
    for (k,p,n) in rows.into_iter().take(200){out.push_str(&format!("{p:<9} {:<15} {n}\n",human(k.saturating_mul(1024))));}
    out
}
#[derive(Default,Debug)]
pub struct Scan {pub bytes:u64,pub files:usize,pub visited:usize,pub limited:bool,pub errors:usize,pub largest:Vec<(u64,PathBuf)>}
/// Bound scan, never follows symlinks, does not cross mounts, skips hidden dirs
/// in document mode. Logical bytes only; no guarantee of reclaimed disk space.
pub fn scan(root:&Path,hidden:bool,limit:usize)->Scan {
    use std::os::unix::fs::MetadataExt;
    let mut r=Scan::default();let Ok(m)=fs::symlink_metadata(root)else{return r};
    if !m.is_dir()||m.file_type().is_symlink(){return r} let dev=m.dev();
    let mut dirs=vec![(root.to_path_buf(),0)];
    while let Some((p,depth))=dirs.pop(){
        if depth>32{r.limited=true;continue}
        let Ok(es)=fs::read_dir(p)else{r.errors+=1;continue};
        for e in es {
            if r.visited>=limit{r.limited=true;return r} r.visited+=1;
            let Ok(e)=e else{r.errors+=1;continue};
            let Ok(m)=fs::symlink_metadata(e.path())else{r.errors+=1;continue};
            if m.dev()!=dev||m.file_type().is_symlink(){continue}
            if m.is_dir(){if hidden||!e.file_name().to_string_lossy().starts_with('.') {dirs.push((e.path(),depth+1));}}
            else if m.is_file(){r.files+=1;r.bytes=r.bytes.saturating_add(m.len());
                if m.len()>=10*1024*1024{r.largest.push((m.len(),e.path()));r.largest.sort_unstable_by(|a,b|b.0.cmp(&a.0));r.largest.truncate(50);}
            }
        }
    }
    r
}
pub fn storage()->String {
    let s=scan(&home(),false,100_000);
    let mut out=format!("Archivos de HOME (directorios visibles): {}\nArchivos: {} · errores: {} · límite alcanzado: {}\n\nArchivos grandes, sin borrado automático:\n",human(s.bytes),s.files,s.errors,s.limited);
    for (n,p) in s.largest{out.push_str(&format!("{:<14} {}\n",human(n),p.display()));} out
}
pub fn cache()->String {
    let h=home();let mut out=String::from("Estimación de espacio lógico; las herramientas deciden qué eliminar.\n");
    for p in [h.join(".cache/pip"),h.join(".cache/uv"),h.join(".cache/thumbnails")]{
        let s=scan(&p,true,30_000);
        out.push_str(&format!("{}: {} ({} archivos; errores {}; parcial {})\n",p.display(),human(s.bytes),s.files,s.errors,s.limited));
    }
    out.push_str("\nLa caché de miniaturas es solo informativa. No se borran documentos, proyectos, imágenes Docker ni modelos IA.");out
}
#[derive(Clone,Copy)]pub enum Cleanup{Uv,Pip}
impl Cleanup{
    pub fn description(self)->&'static str{match self{Self::Uv=>"uv cache prune: elimina entradas que uv considera innecesarias",Self::Pip=>"python3 -m pip cache purge: elimina toda la caché de pip (será necesario volver a descargar paquetes)"}}
    pub fn execute(self)->String{if text("/proc/self/status").lines().find_map(|l|l.strip_prefix("Uid:")).and_then(|l|l.split_whitespace().nth(1))!=Some("0"){match self{Self::Uv=>run("uv",&["cache","prune"],120),Self::Pip=>run("python3",&["-m","pip","cache","purge"],120)}}else{"Limpieza prohibida como root.".into()}}
}
pub fn packages()->String{format!("Paquetes instalados:\n{}\n\nAuditoría dpkg:\n{}\n\nComprobación APT simulada:\n{}\n\nAutoremove simulado (no elimina):\n{}",run("dpkg-query",&["-W","-f=${Package}\t${Version}\n"],15),run("dpkg",&["--audit"],12),run("apt-get",&["-s","check"],15),run("apt-get",&["-s","autoremove"],15))}
pub fn network()->String{format!("Interfaces:\n{}\nRutas:\n{}\nPuertos locales:\n{}",run("ip",&["-brief","address"],8),run("ip",&["route"],8),run("ss",&["-lntu"],8))}
pub fn development()->String{
    let mut out=String::new();
    for cmd in ["git","python3","uv","node","pnpm","docker","ollama","codex","claude","cargo","rustc","flatpak"]{
        let found=env::var_os("PATH").and_then(|p|env::split_paths(&p).map(|dir|dir.join(cmd)).find(|p|p.is_file()));
        out.push_str(&format!("{cmd:<12} {}\n",found.map(|p|p.display().to_string()).unwrap_or("No detectado en PATH".into())));
    }out
}
pub fn health()->String{format!("{}\n\nServicios de usuario fallidos:\n{}\n\nPermisos de HOME:\n{}\n\nAuditoría de paquetes:\n{}",environment(),run("systemctl",&["--user","--failed","--no-pager"],8),run("ls",&["-ld","--",home().to_str().unwrap_or("/")],8),run("dpkg",&["--audit"],10))}
pub fn state_dir()->PathBuf {env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(||home().join(".local/state")).join("chromeos-system-manager")}
pub fn log(event:&str)->io::Result<()>{
    use std::io::Write;use std::os::unix::fs::OpenOptionsExt;
    let dir=state_dir();fs::create_dir_all(&dir)?;
    let mut f=fs::OpenOptions::new().create(true).append(true).mode(0o600).open(dir.join("activity.log"))?;
    let ts=SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    writeln!(f,"{ts}\t{}",event.replace(['\n','\r']," "))
}
pub fn history()->String{let h=text(state_dir().join("activity.log"));if h.is_empty(){"Sin historial de operaciones.".into()}else{h.lines().rev().take(100).collect::<Vec<_>>().join("\n")}}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn units(){assert_eq!(human(1024),"1.0 KiB");assert_eq!(human(0),"0.0 B");}
    #[test]fn scan_does_not_follow_symlinks(){use std::os::unix::fs::symlink;let p=env::temp_dir().join(format!("csm-test-{}",std::process::id()));fs::create_dir(&p).unwrap();fs::write(p.join("file"),[1,2,3]).unwrap();symlink("/",&p.join("outside")).unwrap();let s=scan(&p,true,100);assert_eq!(s.files,1);assert_eq!(s.bytes,3);fs::remove_dir_all(p).unwrap();}
    #[test]fn bounded_scan(){let s=scan(Path::new("/"),false,0);assert_eq!(s.visited,0);assert!(s.limited);}
    #[test]fn command_without_shell(){let out=run("printf",&["%s","; echo unsafe"],2);assert!(out.contains("; echo unsafe"));}
}
