## Qué cambia

<!-- Resumen en una o dos frases. Si cierra una incidencia: Closes #N -->

## Por qué

## Cómo se probó

<!-- Sé concreto: qué ejecutaste y en qué equipo. No marques lo que no hayas hecho. -->

- [ ] `cargo test --locked --no-default-features`
- [ ] `cargo check --locked --all-features`
- [ ] `bash scripts/build-deb.sh`
- [ ] Probada la interfaz (indica arquitectura y versión de Debian)

## Lista de comprobación

- [ ] Sin shell: ejecutable y argumentos literales
- [ ] Toda operación que modifica el sistema pide confirmación, con la opción segura por defecto
- [ ] No se salta el aislamiento de Crostini ni añade telemetría o red
- [ ] Las interfaces existentes se conservan (CLI, ruta del historial, nombres)
- [ ] Documentación y CHANGELOG actualizados
- [ ] No afirmo en la documentación nada que no haya ejecutado
