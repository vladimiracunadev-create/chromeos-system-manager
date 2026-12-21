# Arquitectura

## Principios

1. **Rust + GTK4, nada más.** Sin Electron, sin WebView, sin servidor. Una sola dependencia directa: `gtk4` (opcional).
2. **El invitado Linux no es el anfitrión.** Se informa de lo que Linux ve y se dice. No se intenta saltar el aislamiento de Crostini.
3. **Lo que modifica, confirma.** Cada acción destructiva pasa por un diálogo con la respuesta segura como predeterminada.
4. **Sin shell.** Ejecutable y argumentos literales.
5. **Sin telemetría.** No hay código que abra conexiones.

## Estructura

```
src/
├── lib.rs    Núcleo: diagnósticos, escaneo, ejecución de comandos, historial. Sin GTK.
├── gui.rs    Interfaz GTK4 (característica `gui`, activada por defecto).
└── main.rs   Punto de entrada: línea de comandos o interfaz.
scripts/      build-deb.sh, install-debian.sh
packaging/    Entrada .desktop
```

La característica `gui` permite compilar y probar el núcleo sin GTK:

```bash
cargo test --no-default-features   # núcleo, sin libgtk-4-dev
cargo build --release              # núcleo + interfaz
```

## Flujo de la interfaz

```
clic en «Analizar» ─▶ job(): desactiva botón, «Procesando…»
                      └─ hilo de trabajo ─▶ core::función() ─▶ String
                                                   │ mpsc
        temporizador GTK (100 ms) ◀────────────────┘
        └─ escribe el resultado en el TextView y reactiva el botón
```

La interfaz nunca ejecuta trabajo pesado en el hilo principal. Cada panel es `page(título, descripción, fn() -> String)`; añadir un panel de solo lectura es añadir una función al núcleo y una línea en `launch()`.

## Ejecución de comandos (`core::run`)

| Propiedad | Cómo |
| --- | --- |
| Sin shell | `Command::new(programa).args(args)` |
| Entorno estable | `LC_ALL=C`, `stdin` nulo |
| Tiempo máximo | Sondeo cada 100 ms; al vencer, `kill` + `wait` |
| Salida acotada | Dos hilos drenan `stdout` y `stderr` reteniendo ≤ 300 kB cada uno |
| No bloquea | Si un descendiente retiene las tuberías, se espera 1 s como máximo |

## Escaneo (`core::scan`)

Recorrido iterativo con pila. No sigue enlaces simbólicos (`symlink_metadata`), no cruza montajes (compara `dev`), omite directorios ocultos salvo petición, y se detiene en 100.000 entradas o profundidad 32. Cuenta bytes lógicos; no garantiza espacio recuperable.

## Limpieza (`core::Cleanup`)

Enumeración cerrada con dos variantes, `Uv` y `Pip`. Cada una declara su descripción (lo que ve la persona en el diálogo) y su ejecución (el comando fijo). Se comprueba que el UID efectivo no sea 0. Al terminar, la GUI registra el resultado con `core::log`.

## Historial

`$XDG_STATE_HOME/chromeos-system-manager/activity.log` (por defecto `~/.local/state/…`), modo `0600`, una línea por evento: `<segundos Unix>\t<texto>`. Los saltos de línea del texto se sustituyen por espacios. Solo se muestran las últimas 100 entradas.

## Empaquetado

`scripts/build-deb.sh` compila en modo `release` (LTO ligera, símbolos eliminados), ejecuta las pruebas del núcleo y arma el `.deb` con `dpkg-deb` para la arquitectura de la máquina (`amd64` o `arm64`). Dependencias de ejecución: `libgtk-4-1`, `libc6`, `libgcc-s1`, `coreutils`, `dpkg`, `apt`, `iproute2`.

## Decisiones

| Decisión | Motivo |
| --- | --- |
| Texto monoespaciado en lugar de tablas | Mínimo código y memoria; la salida de los comandos se muestra tal cual. |
| Núcleo sin GTK | Se prueba sin entorno gráfico y puede reutilizarse en la CLI. |
| Dos limpiezas delegadas a `uv` y `pip` | Esas herramientas saben qué es seguro eliminar; la aplicación no borra archivos por su cuenta. |
| `Cargo.lock` versionado y `--locked` | Compilación reproducible; fija `field-offset` 0.3.6 por compatibilidad con `rustc` 1.85. |
