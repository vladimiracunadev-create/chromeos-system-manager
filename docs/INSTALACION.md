# Instalación

## Requisitos

| | |
| --- | --- |
| Sistema | Debian 13 (Trixie), en Chromebook con Linux (Crostini) o en escritorio |
| Arquitectura | `amd64` o `arm64` |
| Dependencias de ejecución | `libgtk-4-1`, `iproute2` (las instala `apt` solo) |
| Para compilar | `cargo rustc build-essential pkg-config libgtk-4-dev` (Rust ≥ 1.85) |

Comprueba tu arquitectura: `dpkg --print-architecture`.

## Activar Linux en el Chromebook

**Configuración → Avanzado → Desarrolladores → Entorno de desarrollo de Linux → Activar.** Instala Debian en un contenedor; no requiere el modo desarrollador. Después abre la **Terminal** desde el lanzador.

## Opción A — `.deb` del release

Pega el bloque completo en la **Terminal de Linux** (no en el navegador). Descarga el paquete de tu arquitectura directamente en Linux, verifica su suma y lo instala; no importa en qué carpeta estés ni dónde guarde archivos el navegador. Al terminar, escribe `chromeos-system-manager`.

```bash
cd "$(mktemp -d)"
V=0.1.0; A="$(dpkg --print-architecture)"
URL="https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v$V"
curl -fsSLO "$URL/chromeos-system-manager_${V}_${A}.deb"
curl -fsSLO "$URL/SHA256SUMS"
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install "./chromeos-system-manager_${V}_${A}.deb"
```

Si prefieres descargar a mano desde [Releases](https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/latest), el archivo debe estar **dentro de Linux**: copia el `.deb` desde *Descargas* a *Archivos de Linux* con la aplicación Archivos, abre la Terminal y ejecuta `sudo apt install ./nombre-del-archivo.deb` desde esa carpeta (`ls` debe mostrarlo).

> Desde ChromeOS 145 el doble clic sobre un `.deb` no instala nada.

## Opción B — desde las fuentes

```bash
git clone https://github.com/vladimiracunadev-create/chromeos-system-manager.git
cd chromeos-system-manager
bash scripts/install-debian.sh
```

El script solicita `sudo` para APT. La primera compilación tarda varios minutos (≈ 11 con 2 núcleos) y descarga dependencias de `crates.io`. No lo ejecutes como root.

## Ejecutar

```bash
chromeos-system-manager            # interfaz
chromeos-system-manager --diagnose # texto, sin interfaz
```

O busca **ChromeOS System Manager** en el lanzador de Linux.

## Actualizar

Descarga el `.deb` nuevo e instálalo con el mismo comando `apt install ./…`; reemplaza al anterior. El historial se conserva.

## Desinstalar

```bash
sudo apt remove chromeos-system-manager
rm -r ~/.local/state/chromeos-system-manager   # opcional: borra el historial
```

## Problemas habituales

| Síntoma | Causa y solución |
| --- | --- |
| `Unsupported file ./…deb given on commandline` | El archivo no está en la carpeta actual de Linux (p. ej. quedó en *Descargas* de ChromeOS) o no es un `.deb`. Usa el bloque de la Opción A, que lo descarga en Linux. |
| `Falta libgtk-4-dev` al compilar | `sudo apt install libgtk-4-dev` |
| `rustc 1.85.1 is not supported by field-offset` | Usa el `Cargo.lock` del repositorio y `--locked`; fija una versión compatible |
| La ventana no abre y aparece `Gtk-WARNING … accessibility bus` | Es un aviso inocuo de Crostini; la ventana debería abrir igualmente |
| «No disponible: uv» en Limpieza | `uv` no está instalado; no es un error |
| En Red: «No disponible: ss» | Instala `iproute2` |
