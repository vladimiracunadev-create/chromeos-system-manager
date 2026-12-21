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

## Opción A — `.deb` del release (recomendada)

#### Paso 0 — ¿Intel/AMD o ARM?

En la **Terminal de Linux** escribe:

```bash
dpkg --print-architecture
```

Si responde `amd64`, usa el primer bloque. Si responde `arm64`, usa el segundo.

#### Paso 1 — instalar (`amd64`, Intel o AMD)

ChromeOS no instala `.deb` con doble clic. Copia estas cuatro líneas en la Terminal de Linux, una vez, y pulsa Enter:

```bash
cd ~
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/chromeos-system-manager_0.1.0_amd64.deb
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
sudo apt install ./chromeos-system-manager_0.1.0_amd64.deb
```

Cuando `sha256sum` diga `OK`, `apt` pedirá confirmar: responde `S` (o `Y`).

#### Paso 1 — instalar (`arm64`)

```bash
cd ~
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/chromeos-system-manager_0.1.0_arm64.deb
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
sudo apt install ./chromeos-system-manager_0.1.0_arm64.deb
```

#### Paso 2 — abrir

Aparece en el lanzador, en **Aplicaciones de Linux**, como **ChromeOS System Manager**. También: escribe `chromeos-system-manager` en la Terminal. No lo ejecutes con `sudo`.

Desinstalar: `sudo apt remove chromeos-system-manager`.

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

| Lo que ves | Qué hacer |
| --- | --- |
| `Unsupported file … given on commandline` | El `.deb` no está en la carpeta donde estás. Ejecuta `cd ~` y repite el bloque completo: así se descarga ahí mismo |
| `Unable to locate package` | Falta el `./` delante del nombre del archivo |
| `curl: (22) … 404` | El nombre no coincide con el de tu arquitectura: revisa el Paso 0 |
| `sha256sum` no dice `OK` | No instales el archivo; descárgalo de nuevo |
| `dpkg: dependency problems` | `sudo apt --fix-broken install` |
| `libgtk-4-1 … not installable` | Tu contenedor es anterior a Debian 13: actualízalo |
| «No compatible» al hacer doble clic en el `.deb` | Es normal: se instala solo desde la Terminal, con los comandos de arriba |
| Aviso `Gtk-WARNING … accessibility bus` | Es inocuo; la ventana abre igualmente |
