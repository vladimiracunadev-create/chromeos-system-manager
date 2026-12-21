# ChromeOS System Manager 0.1.0

Primera versión pública: administrador de escritorio para Debian en Chromebook (Crostini), escrito en Rust y GTK4, sin Electron, sin servidor y sin telemetría.

## Qué incluye

- Nueve paneles: **Resumen**, **Procesos**, **Almacenamiento**, **Limpieza**, **Paquetes**, **Red**, **Desarrollo**, **Diagnóstico** e **Historial**.
- Limpieza confirmada de las cachés de `uv` y `pip`. **Cancelar** es la respuesta predeterminada y no ejecuta nada.
- Línea de comandos de solo lectura: `--diagnose`, `--scan`, `--version`.
- Sin shell, sin red, sin borrado de documentos y sin ejecución como root.

## Qué archivo descargar

| Tu caso | Qué usar |
| --- | --- |
| Chromebook Intel o AMD, o Debian de escritorio `amd64` | `chromeos-system-manager_0.1.0_amd64.deb` |
| Chromebook ARM, o Debian `arm64` | `chromeos-system-manager_0.1.0_arm64.deb` |
| No sé cuál tengo | Ejecuta `dpkg --print-architecture` (Paso 0, abajo) |
| Quiero comprobar la descarga | `SHA256SUMS` |
| Tengo Chromebook pero no he activado Linux | Antes: **Configuración → Avanzado → Desarrolladores → Entorno de desarrollo de Linux → Activar** |

No tienes que descargar nada con el navegador: los comandos de abajo lo descargan por ti.

## Cómo instalar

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

## Cómo actualizar

Repite el Paso 1 con la versión nueva: reemplaza a la anterior y conserva tu historial.

## Qué hacer si falla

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

Guías completas: [instalación](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/docs/INSTALACION.md) · [uso](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/docs/USO.md) · [preguntas frecuentes](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/docs/FAQ.md). Si nada lo resuelve, [abre una incidencia](https://github.com/vladimiracunadev-create/chromeos-system-manager/issues/new/choose).

## Qué está probado y qué no

- ✅ Núcleo: 4 pruebas superadas. Interfaz compilada y ejecutada en Debian 13 `amd64`. Cancelar la confirmación comprobado. Descarga y verificación de este `.deb` comprobadas.
- 🟡 Los paquetes de ambas arquitecturas los compila la CI de GitHub; el de `arm64` **no** se ha probado en un Chromebook ARM.
- 🟡 La limpieza real de `uv`/`pip` sobre un Chromebook físico está pendiente de validar.

Cambios completos: [CHANGELOG.md](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/CHANGELOG.md). Verificación: [docs/TESTING.md](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/docs/TESTING.md).
