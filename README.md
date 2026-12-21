<div align="center">

# ChromeOS System Manager

**Administrador de escritorio para Debian en Chromebook (Crostini): diagnóstico, almacenamiento y limpieza confirmada, con Rust y GTK4 — sin Electron, sin servidor y sin telemetría.**

[![CI](https://github.com/vladimiracunadev-create/chromeos-system-manager/actions/workflows/ci.yml/badge.svg)](https://github.com/vladimiracunadev-create/chromeos-system-manager/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/vladimiracunadev-create/chromeos-system-manager?label=release)](https://github.com/vladimiracunadev-create/chromeos-system-manager/releases)
[![Licencia](https://img.shields.io/badge/licencia-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.85+-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GTK4](https://img.shields.io/badge/GTK-4-4A86CF?logo=gtk&logoColor=white)](https://www.gtk.org/)
[![Debian](https://img.shields.io/badge/Debian-Trixie%20amd64%20%7C%20arm64-A81D33?logo=debian&logoColor=white)](https://www.debian.org/)
[![Telemetría](https://img.shields.io/badge/telemetr%C3%ADa-ninguna-brightgreen.svg)](#seguridad-por-diseño)

[**Descargar el .deb**](https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/latest) · [Qué es](#qué-es) · [Instalación](#instalación) · [Uso](#uso) · [Seguridad](#seguridad-por-diseño) · [Arquitectura](docs/ARQUITECTURA.md) · [Verificación](docs/TESTING.md) · [Estado](#estado-del-proyecto)

<img src="docs/img/01-resumen.png" alt="Ventana principal de ChromeOS System Manager mostrando el resumen del entorno Linux: sistema, CPU, RAM y disco" width="900">

</div>

---

## Qué es

Una aplicación de escritorio nativa para el contenedor **Debian de un Chromebook** (Crostini) y para Debian de escritorio. Responde en un solo lugar a las preguntas de mantenimiento habituales: *¿cuánta RAM y disco me queda?, ¿qué ocupa espacio en mi `HOME`?, ¿hay paquetes rotos?, ¿qué herramientas de desarrollo tengo?* y, si lo decides, libera las cachés de `pip` y `uv`.

Está pensada para equipos modestos (Celeron, 4 GB de RAM): un binario de **≈ 0,7 MB**, un `.deb` de **≈ 250 KB** y ninguna dependencia de ejecución más allá de GTK4.

| | |
| --- | --- |
| **Para quién** | Quien usa Linux en un Chromebook, o Debian en escritorio, y quiere ver qué pasa en su entorno sin abrir cinco comandos. |
| **Qué ve** | Solo lo que ve el invitado Linux: CPU, memoria, disco de `HOME`, procesos, red y paquetes del contenedor. |
| **Qué no hace** | No toca ChromeOS, Android, el firmware ni los perfiles de Chrome. No es antivirus. No repara ni instala paquetes. |
| **Qué cambia** | Únicamente dos acciones de limpieza —`uv cache prune` y `pip cache purge`—, siempre tras una confirmación explícita. |
| **Idioma** | Interfaz y documentación en español. |

> **Alcance honesto.** Crostini es un invitado: las métricas **no representan** necesariamente todo el Chromebook. Cada pantalla lo recuerda en su texto de ayuda.

## Capturas

<div align="center">
<img src="docs/img/02-almacenamiento.png" alt="Almacenamiento: archivos de HOME y lista de archivos grandes sin borrado automático" width="430">
<img src="docs/img/03-limpieza.png" alt="Limpieza: estimación de cachés de pip, uv y miniaturas, con los botones de limpieza" width="430">
<img src="docs/img/04-confirmacion.png" alt="Diálogo de confirmación antes de ejecutar una limpieza: Cancelar es la respuesta predeterminada" width="430">
<img src="docs/img/05-paquetes.png" alt="Paquetes: inventario dpkg, auditoría y simulaciones de APT" width="430">
<img src="docs/img/06-desarrollo.png" alt="Desarrollo: herramientas detectadas en PATH" width="430">
<img src="docs/img/08-historial.png" alt="Historial local de acciones de limpieza" width="430">
</div>

<sub>Capturas reales de la versión 0.1.0 sobre Debian 13 (Trixie) amd64, con un `HOME` de demostración aislado. El diálogo de confirmación es el real, recortado y colocado sobre la ventana porque el entorno de captura no tenía gestor de ventanas. Cómo se tomaron: [docs/TESTING.md](docs/TESTING.md#capturas).</sub>

## Funciones

| Panel | Qué muestra | ¿Modifica algo? |
| --- | --- | --- |
| **Resumen** | Sistema operativo, arquitectura, detección de Crostini, CPU, RAM y disco de `HOME` | No |
| **Procesos** | Hasta 200 procesos ordenados por memoria residente (RSS) | No; no termina procesos |
| **Almacenamiento** | Tamaño de `HOME` (límite 100.000 entradas) y los 50 archivos de más de 10 MiB | No |
| **Limpieza** | Estimación lógica de las cachés de `pip`, `uv` y miniaturas | **Solo** `uv` y `pip`, con confirmación |
| **Paquetes** | Inventario `dpkg`, `dpkg --audit`, `apt-get -s check` y `autoremove` simulado | No |
| **Red** | Interfaces, rutas y puertos locales en escucha | No |
| **Desarrollo** | `git`, `python3`, `uv`, `node`, `pnpm`, `docker`, `ollama`, `codex`, `claude`, `cargo`, `rustc`, `flatpak` en `PATH` | No |
| **Diagnóstico** | Servicios de usuario fallidos, permisos de `HOME` y auditoría de paquetes | No |
| **Historial** | Últimas 100 acciones de limpieza, guardadas en local | No |

### Línea de comandos (solo lectura)

```bash
chromeos-system-manager --diagnose   # resumen + diagnóstico
chromeos-system-manager --scan       # almacenamiento + cachés
chromeos-system-manager --version
chromeos-system-manager --help
```

## Instalación

Requiere **Debian 13 (Trixie)**, en `amd64` o `arm64`. Tienes dos caminos.

### A — Paquete `.deb` del release (recomendado)

### Paso 0 — ¿Intel/AMD o ARM?

En la **Terminal de Linux** escribe:

```bash
dpkg --print-architecture
```

Si responde `amd64`, usa el primer bloque. Si responde `arm64`, usa el segundo.

### Paso 1 — instalar (`amd64`, Intel o AMD)

ChromeOS no instala `.deb` con doble clic. Copia estas cuatro líneas en la Terminal de Linux, una vez, y pulsa Enter:

```bash
cd ~
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/chromeos-system-manager_0.1.0_amd64.deb
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
sudo apt install ./chromeos-system-manager_0.1.0_amd64.deb
```

Cuando `sha256sum` diga `OK`, `apt` pedirá confirmar: responde `S` (o `Y`).

### Paso 1 — instalar (`arm64`)

```bash
cd ~
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/chromeos-system-manager_0.1.0_arm64.deb
curl -LO https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/download/v0.1.0/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
sudo apt install ./chromeos-system-manager_0.1.0_arm64.deb
```

### Paso 2 — abrir

Aparece en el lanzador, en **Aplicaciones de Linux**, como **ChromeOS System Manager**. También: escribe `chromeos-system-manager` en la Terminal. No lo ejecutes con `sudo`.

Desinstalar: `sudo apt remove chromeos-system-manager`.

### B — Compilar desde las fuentes

```bash
git clone https://github.com/vladimiracunadev-create/chromeos-system-manager.git
cd chromeos-system-manager
bash scripts/install-debian.sh
```

El script pide privilegios a APT, instala `cargo rustc build-essential pkg-config libgtk-4-dev iproute2`, construye el `.deb` y lo instala. La primera compilación tarda varios minutos (≈ 11 en un equipo de 2 núcleos) y necesita red para `crates.io`.

Compilación manual:

```bash
sudo apt update
sudo apt install cargo rustc build-essential pkg-config libgtk-4-dev iproute2
cargo test --locked --no-default-features   # núcleo sin GTK
cargo run --release                          # interfaz
bash scripts/build-deb.sh                    # genera dist/*.deb
```

### Desinstalar

```bash
sudo apt remove chromeos-system-manager
```

El historial se conserva en `~/.local/state/chromeos-system-manager/` (o `$XDG_STATE_HOME`); bórralo a mano si no lo quieres.

## Uso

1. Abre la aplicación: el **Resumen** se calcula al iniciar.
2. Elige un panel en la barra lateral y pulsa **Analizar / actualizar**. Los análisis corren en un hilo aparte; la ventana no se bloquea.
3. Para liberar espacio: **Limpieza → Podar caché uv** o **Vaciar caché pip**. Aparece un diálogo que describe el comando exacto; **Cancelar** es la opción predeterminada y no ejecuta nada.
4. Consulta **Historial** para ver qué se limpió y cuándo.

Guía completa, con interpretación de cada panel: [docs/USO.md](docs/USO.md).

## Seguridad por diseño

- **Sin shell.** Los comandos externos se lanzan con ejecutable y argumentos literales (`Command::new(..).args(..)`); no hay interpolación de cadenas.
- **Confirmación explícita** antes de cualquier acción que modifique el sistema, con la respuesta segura como predeterminada.
- **No se ejecuta como root:** la limpieza se rechaza si el UID es 0.
- **Procesos acotados:** cada comando tiene tiempo máximo y se retienen como mucho 300 kB de salida.
- **Escaneo contenido:** no sigue enlaces simbólicos, no cruza montajes, limita entradas y profundidad (32).
- **Sin telemetría ni red:** la aplicación no abre conexiones; el historial es un archivo local con permisos `0600`.
- **Sin borrado de documentos:** nunca elimina archivos del usuario.

Modelo de amenazas y límites: [SECURITY.md](SECURITY.md). Diseño: [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md).

## Estado del proyecto

| Elemento | Estado |
| --- | --- |
| Núcleo (`cargo test --no-default-features`) | ✅ 4 pruebas superadas en Debian 13 amd64 |
| Interfaz GTK4 | ✅ Compilada y ejecutada en Debian 13 amd64; capturas reales |
| Cancelar la confirmación no ejecuta nada | ✅ Comprobado: sin entrada en el historial |
| Paquete `.deb` | ✅ Construido e inspeccionado (`dpkg-deb --info`, `-c`) en amd64 |
| `arm64` | 🟡 Lo compila el CI en un runner ARM; **no** se ha probado en un Chromebook ARM |
| Limpieza real de `uv`/`pip` con datos reales | 🟡 Pendiente de validar en un Chromebook |
| Accesibilidad con lector de pantalla | 🟡 Pendiente |

Lo que sigue y lo que no se hará: [docs/ROADMAP.md](docs/ROADMAP.md). Cambios por versión: [CHANGELOG.md](CHANGELOG.md).

## Documentación

[Uso](docs/USO.md) · [Arquitectura](docs/ARQUITECTURA.md) · [Instalación](docs/INSTALACION.md) · [Preguntas frecuentes](docs/FAQ.md) · [Verificación](docs/TESTING.md) · [Hoja de ruta](docs/ROADMAP.md) · [Contribuir](CONTRIBUTING.md) · [Seguridad](SECURITY.md) · [Código de conducta](CODE_OF_CONDUCT.md)

## Proyectos relacionados

- [chromeos-file-explorer](https://github.com/vladimiracunadev-create/chromeos-file-explorer) — explorador de archivos para Chromebook, instalable desde Chrome o como `.deb`.

## Licencia

[MIT](LICENSE). Proyecto independiente: no está afiliado a Google ni a Microsoft.
