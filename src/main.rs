use chromeos_system_manager as core;
#[cfg(feature="gui")]mod gui;
fn main(){
    match std::env::args().nth(1).as_deref(){
        Some("--version")=>println!("{}",env!("CARGO_PKG_VERSION")),
        Some("--diagnose")=>println!("{}\n\n{}",core::overview(),core::health()),
        Some("--scan")=>println!("{}\n{}",core::storage(),core::cache()),
        Some("--help")=>println!("chromeos-system-manager [--diagnose | --scan | --version]"),
        None=>{#[cfg(feature="gui")]gui::launch();#[cfg(not(feature="gui"))]println!("Compilado sin GUI. Usa --diagnose o --scan.");}
        Some(_)=>{eprintln!("Opción desconocida. Usa --help");std::process::exit(2);}
    }
}
