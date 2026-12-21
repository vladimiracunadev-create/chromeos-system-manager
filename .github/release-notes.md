# ChromeOS System Manager 0.1.0

Primera versión pública: administrador de escritorio para Debian en Chromebook (Crostini), escrito en Rust y GTK4, sin Electron, sin servidor y sin telemetría.

## Qué incluye

- Nueve paneles: **Resumen**, **Procesos**, **Almacenamiento**, **Limpieza**, **Paquetes**, **Red**, **Desarrollo**, **Diagnóstico** e **Historial**.
- Limpieza confirmada de las cachés de `uv` y `pip`. **Cancelar** es la respuesta predeterminada y no ejecuta nada.
- Línea de comandos de solo lectura: `--diagnose`, `--scan`, `--version`.
- Sin shell, sin red, sin borrado de documentos y sin ejecución como root.

## Qué archivo descargar

| Tu caso | Archivo |
| --- | --- |
| Chromebook Intel o AMD, o Debian de escritorio `amd64` | `chromeos-system-manager_0.1.0_amd64.deb` |
| Chromebook ARM, o Debian `arm64` | `chromeos-system-manager_0.1.0_arm64.deb` |
| Verificar la descarga | `SHA256SUMS` |

## Instalar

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

Requiere Debian 13 (Trixie). Desde ChromeOS 145 el doble clic sobre un `.deb` no instala nada.

## Estado de la verificación

- ✅ Núcleo: 4 pruebas superadas. Interfaz compilada y ejecutada en Debian 13 `amd64`. Cancelar la confirmación comprobado.
- 🟡 Los paquetes de ambas arquitecturas los compila la CI de GitHub; el de `arm64` **no** se ha probado en un Chromebook ARM.
- 🟡 La limpieza real de `uv`/`pip` sobre un Chromebook físico está pendiente de validar.

Cambios completos: [CHANGELOG.md](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/CHANGELOG.md). Verificación: [docs/TESTING.md](https://github.com/vladimiracunadev-create/chromeos-system-manager/blob/main/docs/TESTING.md).
