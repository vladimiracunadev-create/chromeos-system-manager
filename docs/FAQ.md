# Preguntas frecuentes

**`apt` dice «Unsupported file … given on commandline».**
El `.deb` no está en la carpeta donde ejecutas el comando (lo habitual: se guardó en *Descargas* de ChromeOS, fuera de Linux) o no se descargó completo. Ejecuta el bloque de instalación de [docs/INSTALACION.md](INSTALACION.md#opción-a--deb-del-release-recomendada): descarga, verifica e instala dentro de Linux.

**¿Sustituye a la configuración de ChromeOS?**
No. Solo ve el contenedor Linux. No modifica ChromeOS, Android, el firmware ni los perfiles de Chrome.

**¿Por qué la RAM o el disco no coinciden con los de mi Chromebook?**
Crostini es un invitado con recursos limitados por ChromeOS. Las cifras son las que ve Linux, y la aplicación lo indica.

**¿Envía algo a internet?**
No. No abre conexiones y no tiene telemetría. El historial es un archivo local.

**¿Puede borrar mis documentos?**
No. Lo único que modifica son las cachés de `uv` (`uv cache prune`) y `pip` (`pip cache purge`), y solo tras tu confirmación. Los análisis de archivos grandes solo listan.

**¿Qué pasa si pulso «Cancelar» o cierro el diálogo de limpieza?**
Nada: no se ejecuta ningún comando ni se escribe en el historial. Está comprobado en [docs/TESTING.md](TESTING.md).

**¿Por qué «Vaciar caché pip» vacía *toda* la caché?**
Porque es lo que hace `pip cache purge`. No afecta a los paquetes instalados, pero la próxima instalación descargará de nuevo.

**¿Puedo terminar procesos desde la aplicación?**
No. El panel **Procesos** es de solo lectura. Terminar procesos de forma segura (por `pidfd`, con identidad verificada) está en la [hoja de ruta](ROADMAP.md).

**¿Por qué «Almacenamiento» muestra un total menor que `du`?**
Omite directorios ocultos, enlaces simbólicos y otros montajes, y se detiene en 100.000 entradas. Si ocurre lo último, lo indica.

**¿Funciona en Debian de escritorio, no solo en Chromebook?**
Sí. Dirá «Crostini no confirmado» y el resto funciona igual.

**¿Y en Ubuntu u otras distribuciones?**
No está soportado ni probado: el paquete es para Debian 13. Puedes compilar desde las fuentes bajo tu responsabilidad.

**¿Hay versión para ARM?**
Se compila para `arm64` en el CI, pero aún no se ha probado en un Chromebook ARM real.

**¿Por qué la interfaz solo está en español?**
Es una decisión de la versión inicial; la internacionalización está en la [hoja de ruta](ROADMAP.md).

**¿Es seguro ejecutarla con `sudo`?**
No lo hagas. La limpieza se rechaza como root y no hay razón para elevar privilegios.

**¿Cómo reporto un fallo?**
Abre una [incidencia](https://github.com/vladimiracunadev-create/chromeos-system-manager/issues/new/choose). Para vulnerabilidades, usa el aviso privado descrito en [SECURITY.md](../SECURITY.md).
