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

1. Descarga desde [Releases](https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/latest) el `.deb` de tu arquitectura y `SHA256SUMS`.
2. Verifica e instala:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./chromeos-system-manager_0.1.0_amd64.deb
```

Si descargaste con el navegador de ChromeOS, el archivo queda en **Descargas**; muévelo a **Archivos de Linux** o copia desde `/mnt/chromeos/MyFiles/Downloads/`.

> Desde ChromeOS 145 el doble clic sobre un `.deb` no instala nada: usa `apt` en la Terminal.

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
| `Falta libgtk-4-dev` al compilar | `sudo apt install libgtk-4-dev` |
| `rustc 1.85.1 is not supported by field-offset` | Usa el `Cargo.lock` del repositorio y `--locked`; fija una versión compatible |
| La ventana no abre y aparece `Gtk-WARNING … accessibility bus` | Es un aviso inocuo de Crostini; la ventana debería abrir igualmente |
| «No disponible: uv» en Limpieza | `uv` no está instalado; no es un error |
| En Red: «No disponible: ss» | Instala `iproute2` |
