# Verificación

Qué se comprobó, cómo y dónde. Lo no ejecutado está marcado como pendiente.

## Resultados de la versión 0.1.0

Entorno: Debian GNU/Linux 13 (Trixie) `amd64` dentro de Crostini (2 núcleos, 6,4 GiB de RAM visibles), `rustc`/`cargo` 1.85.1, GTK 4.18.6.

| Comprobación | Resultado |
| --- | --- |
| `cargo test --locked --no-default-features` | ✅ 4 pruebas superadas |
| `cargo build --release --locked` (con GTK) | ✅ compila; binario de 703 KB |
| `--version`, `--help`, `--diagnose`, opción desconocida | ✅ salida correcta; código 2 en la desconocida |
| Interfaz abre y los paneles responden | ✅ ejecutada bajo Xvfb; recorridos Resumen, Almacenamiento, Limpieza, Paquetes, Desarrollo, Diagnóstico, Historial |
| Cancelar la confirmación no ejecuta el comando | ✅ tras **Cancelar** (Escape) no existe `activity.log` |
| `bash scripts/build-deb.sh` | ✅ `.deb` de ≈ 250 KB; inspeccionado con `dpkg-deb --info` y `-c` |
| Compilación `arm64` | 🟡 en el CI (runner ARM); sin prueba en hardware |
| Limpieza real de `uv`/`pip` con cachés reales | 🟡 pendiente en Chromebook físico |
| Instalar, lanzar y desinstalar el `.deb` en Crostini | 🟡 pendiente |
| Accesibilidad (lector de pantalla, teclado) | 🟡 pendiente |
| Consumo real de RAM/CPU en un Celeron | 🟡 pendiente |

## Pruebas automáticas

```bash
cargo test --locked --no-default-features
```

| Prueba | Garantiza |
| --- | --- |
| `units` | Formato de tamaños (`human`) |
| `scan_does_not_follow_symlinks` | Un enlace a `/` no se recorre |
| `bounded_scan` | Con límite 0 no se visita nada y se marca como limitado |
| `command_without_shell` | `; echo unsafe` llega como texto literal, no se interpreta |

## Lista manual para cada versión

En Debian Trixie:

1. `cargo test --locked --no-default-features` y `cargo check --locked --all-features`.
2. `cargo run --release`; recorrer todos los paneles.
3. Limpieza: **Cancelar** y cerrar el diálogo no deben ejecutar nada ni escribir en el historial.
4. Limpieza real con un usuario de pruebas y cachés descartables; confirmar el resultado y el historial.
5. `bash scripts/build-deb.sh`; `dpkg-deb --info dist/*.deb`; instalar, lanzar, desinstalar.
6. Probar en Crostini normal, sin modo desarrollador.
7. Ventana pequeña (1366×768), teclado y lector de pantalla.

## Capturas

Las imágenes de `docs/img/` son capturas reales de la aplicación compilada, tomadas así:

1. Servidor X virtual: `Xvfb :99 -screen 0 1100x720x24`.
2. `GDK_BACKEND=x11 GSK_RENDERER=cairo GTK_A11Y=none` y un `HOME` de demostración aislado, con archivos ficticios y `PATH=/usr/bin:/bin`, para no mostrar rutas ni herramientas personales.
3. `xdotool` para pulsar la barra lateral y **Analizar / actualizar**; `import -window` (ImageMagick) para capturar.
4. El diálogo de confirmación se capturó tal cual y se superpuso a la ventana con ImageMagick, porque sin gestor de ventanas aparece en la esquina.

No se publican los paneles **Procesos**, **Red** y **Diagnóstico**: muestran nombres de procesos, direcciones IP y el nombre de usuario del equipo de captura.
