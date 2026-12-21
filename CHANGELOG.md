# Registro de cambios

Todos los cambios relevantes de este proyecto se documentan aquí.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el versionado es [SemVer](https://semver.org/lang/es/).

## [No publicado]

## [0.1.0] - 2026-12-21

Primera versión pública. Cómo se usa cada panel: [docs/USO.md](docs/USO.md). Qué se verificó y cómo: [docs/TESTING.md](docs/TESTING.md).

### Añadido

- Interfaz GTK4 con nueve paneles: Resumen, Procesos, Almacenamiento, Limpieza, Paquetes, Red, Desarrollo, Diagnóstico e Historial.
- Análisis en un hilo aparte: la ventana no se bloquea mientras se ejecutan `df`, `dpkg`, `apt-get -s`, `ip` o `ss`.
- Limpieza confirmada de las cachés de `uv` (`uv cache prune`) y `pip` (`python3 -m pip cache purge`), con diálogo que describe el comando y **Cancelar** como respuesta predeterminada.
- Historial local de limpiezas en `~/.local/state/chromeos-system-manager/activity.log` (permisos `0600`).
- Línea de comandos de solo lectura: `--diagnose`, `--scan`, `--version` y `--help`.
- Paquete `.deb` reproducible (`scripts/build-deb.sh`) para `amd64` y `arm64`, y script de instalación desde las fuentes.
- `Cargo.lock` incluido; la CI y el empaquetador compilan con `--locked`.
- Flujo de publicación (`release.yml`): compila el `.deb` en `debian:trixie` para amd64 y arm64, genera `SHA256SUMS` y lo adjunta al release.
- Documentación: README con capturas, SECURITY, CONTRIBUTING, CODE_OF_CONDUCT y guías en `docs/`.
- Plantillas de incidencias y de *pull request*, y Dependabot para Cargo y Actions.

### Seguridad

- Los comandos externos se ejecutan sin shell, con argumentos literales, tiempo máximo y salida acotada a 300 kB.
- Los lectores de salida no bloquean la interfaz aunque un proceso descendiente retenga las tuberías.
- La limpieza se rechaza si el proceso se ejecuta como root.
- El escaneo no sigue enlaces simbólicos, no cruza montajes y limita entradas (100.000) y profundidad (32).

### Corregido

- La compilación fallaba con el `rustc` 1.85 de Debian Trixie porque `field-offset` 0.3.7 exige 1.87. El `Cargo.lock` fija la 0.3.6 y se declara `rust-version = "1.85"`.
- `scripts/build-deb.sh` dejaba el directorio raíz del paquete con permisos `0700`; ahora es `0755`.
- La versión del paquete y del instalador se lee de `Cargo.toml` en lugar de estar escrita a mano en dos sitios.

### Limitaciones conocidas

- Las métricas son las del invitado Linux, no las de ChromeOS.
- La limpieza real de `uv` y `pip` sobre un Chromebook físico está pendiente de validar.
- No hay pruebas gráficas automatizadas ni validación con lector de pantalla.

[No publicado]: https://github.com/vladimiracunadev-create/chromeos-system-manager/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/vladimiracunadev-create/chromeos-system-manager/releases/tag/v0.1.0
