# Cómo contribuir

Gracias por tu interés. El proyecto es pequeño y tiene reglas explícitas: léelas antes de abrir un *pull request*.

## Antes de empezar

- Busca si ya existe una incidencia sobre el tema.
- Para cambios grandes (un panel nuevo, una acción que modifique el sistema), abre primero una incidencia y acordemos el alcance.
- Lee [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md) y [AGENTS.md](AGENTS.md).

## Entorno

Debian 13 (Trixie), `amd64` o `arm64`:

```bash
sudo apt install cargo rustc build-essential pkg-config libgtk-4-dev iproute2
cargo test --locked --no-default-features   # núcleo, sin GTK
cargo check --locked --all-features         # incluye la interfaz
cargo run --release                          # abre la aplicación
```

## Antes de enviar

Todo *pull request* debe pasar, en local:

```bash
cargo test --locked --no-default-features
cargo check --locked --all-features
bash scripts/build-deb.sh
```

La CI repite estas comprobaciones sobre `debian:trixie` en `amd64` y `arm64`.

## Reglas del código

- **Rust y GTK4.** Sin Electron, sin servidor web, sin WebView.
- **Sin shell.** Los comandos externos se lanzan con `run(programa, &[args], segundos)`. Prohibido `sh -c` y componer cadenas con datos externos.
- **Confirmación explícita** antes de toda operación destructiva, con la respuesta segura como predeterminada. Una acción nueva que modifique el sistema se añade a `Cleanup` y pasa por el mismo diálogo.
- **No se salta el aislamiento de Crostini:** nada que intente actuar sobre el anfitrión ChromeOS.
- **Sin telemetría** ni conexiones de red.
- **Las interfaces existentes se conservan:** opciones de línea de comandos, ruta del historial, nombre del paquete y del ejecutable.
- **El núcleo (`src/lib.rs`) no depende de GTK** y tiene pruebas; la GUI (`src/gui.rs`) es una capa fina.
- Los mensajes para la persona usuaria van **en español**, concretos y sin jerga interna.
- Debe seguir compilando con el `rustc` de Debian Trixie (1.85). No subas dependencias que exijan más sin acordarlo.
- `Cargo.lock` se versiona.

## Documentación

- Si cambias el comportamiento, actualiza el `README.md` y el documento de `docs/` correspondiente **en el mismo** *pull request*.
- Mantén la documentación en español al día.
- **No afirmes que algo está probado si no lo has ejecutado.** El `README.md` distingue lo verificado (✅) de lo pendiente (🟡): conserva esa distinción.
- Las capturas deben salir de la aplicación real y no mostrar rutas, nombres de usuario, procesos ni direcciones IP personales. Ver [docs/TESTING.md](docs/TESTING.md#capturas).

## Publicar una versión

1. Actualiza `version` en `Cargo.toml` y refresca `Cargo.lock` (`cargo update -p chromeos-system-manager`).
2. Añade la sección al [CHANGELOG.md](CHANGELOG.md) y actualiza `.github/release-notes.md`.
3. Etiqueta `vX.Y.Z` en `main` y súbela: `release.yml` compila los `.deb` y los adjunta al release.

Nunca se adjuntan binarios que no haya compilado la CI o que no se hayan compilado y probado antes.
