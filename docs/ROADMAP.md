# Hoja de ruta

## Hecho

**0.1.0** — Núcleo y interfaz GTK4, nueve paneles, limpieza confirmada de `uv` y `pip`, historial local, CLI de solo lectura, `.deb` para `amd64` y `arm64`, CI y publicación automatizada. Ver [CHANGELOG.md](../CHANGELOG.md).

## Siguiente (tras validar en Chromebook)

- Adaptadores Crostini / Debian nativo / WSL detectados explícitamente, mostrando el alcance de cada métrica.
- Internacionalización y accesibilidad.
- Métricas continuas y exportación con redacción de datos sensibles.
- Historial estructurado, rotación de registros y pruebas de errores.
- **Procesos:** terminación mediante `pidfd`, con identidad y permisos verificados; nunca por nombre.
- **Paquetes:** previsualización de cambios y autorización con PolicyKit, sin `sudo` embebido.
- **Tareas:** temporizadores de usuario, desactivados por defecto.
- **Docker:** inventario de contenedores e imágenes antes de cualquier poda; volúmenes excluidos por defecto.
- **Copias de seguridad:** verificación y restauración, sin prometer control de la copia de ChromeOS.
- Integración opcional por CLI y contratos versionados con [chromeos-file-explorer](https://github.com/vladimiracunadev-create/chromeos-file-explorer) y rootcause-chromeos-inspector; nunca modificar sus repositorios automáticamente.
- Pruebas gráficas automatizadas, firma de paquetes y repositorio APT.
- Agente local opcional, con herramientas restringidas, aprobación previa y sin envío automático de diagnósticos.

## No se hará

- Electron, WebView o servidor web.
- Telemetría o envío automático de diagnósticos.
- Saltarse el aislamiento de Crostini ni actuar sobre el anfitrión ChromeOS.
- Borrar documentos, proyectos, imágenes Docker o modelos de IA de forma automática.
