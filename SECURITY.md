# Política de seguridad

## Versiones con soporte

| Versión | Soporte |
| --- | --- |
| 0.1.x | ✅ |

Mientras el proyecto esté en 0.x, solo la última versión publicada recibe correcciones.

## Reportar una vulnerabilidad

**No abras una incidencia pública.** Usa el aviso privado de GitHub:

1. Pestaña **Security** del repositorio → **Report a vulnerability**.
2. Describe el problema, los pasos para reproducirlo y el impacto.
3. Indica la versión, la arquitectura (`amd64` o `arm64`) y la salida de `cat /etc/os-release`.

Respuesta estimada: 7 días naturales para acusar recibo. El proyecto lo mantiene una persona en su tiempo libre; no hay compromiso de plazo de corrección ni programa de recompensas.

## Modelo de amenazas

La aplicación es un programa local que se ejecuta con los privilegios del usuario, sin red y sin servidor.

**Dentro del alcance**

- Ejecución de comandos arbitrarios por interpolación o por una ruta/argumento manipulado.
- Que una acción de limpieza se ejecute sin confirmación, o tras **Cancelar** o cerrar el diálogo.
- Que la limpieza funcione como `root`.
- Borrado o modificación de archivos del usuario fuera de lo que hacen `uv cache prune` y `pip cache purge`.
- Seguir enlaces simbólicos o cruzar montajes durante el escaneo.
- Bloqueo de la interfaz o consumo de memoria no acotado por la salida de un comando.
- Permisos del historial más amplios que `0600`, o escritura fuera de `$XDG_STATE_HOME`.

**Fuera del alcance**

- Un sistema local ya comprometido, o un `PATH` manipulado: la aplicación resuelve `uv`, `python3`, `df`, `dpkg`, `apt-get`, `ip` y `ss` por `PATH`.
- Carreras concurrentes maliciosas durante el escaneo (otro proceso que sustituye archivos mientras se recorren).
- Lo que ChromeOS concede o comparte con el contenedor Linux.
- Vulnerabilidades de GTK, `uv`, `pip`, `dpkg` o `apt`; repórtalas a sus proyectos.
- Ejecutar la aplicación como `root`: no está previsto ni soportado.

## Defensas implementadas

| Defensa | Dónde |
| --- | --- |
| Ejecutable y argumentos literales, sin shell | `run()` en `src/lib.rs` |
| Tiempo máximo por comando y salida acotada (300 kB) | `run()` |
| Entorno `LC_ALL=C` y `stdin` nulo en los procesos hijos | `run()` |
| Confirmación gráfica con **Cancelar** como respuesta predeterminada | `clean_button()` en `src/gui.rs` |
| Limpieza rechazada si el UID efectivo es 0 | `Cleanup::execute()` |
| Escaneo sin enlaces simbólicos ni cruce de montajes, con límites | `scan()` |
| Historial con permisos `0600`, una línea por evento, sin saltos de línea inyectables | `log()` |
| Sin dependencias de red ni telemetría | `Cargo.toml` (solo `gtk4`) |

## Privacidad

La aplicación no envía nada a ningún sitio. Un diagnóstico puede contener rutas, nombres de usuario, procesos y direcciones IP: **revísalo antes de compartirlo** en una incidencia.
