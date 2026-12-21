# Guía de uso

ChromeOS System Manager tiene una barra lateral con nueve paneles. Todos, salvo **Limpieza**, son de solo lectura. En cada uno pulsa **Analizar / actualizar** para recalcular; el análisis corre en segundo plano y el botón se desactiva mientras tanto.

![Resumen](img/01-resumen.png)

## Paneles

### Resumen
Sistema operativo, arquitectura, si el entorno parece Crostini, uso de CPU (muestra de 300 ms), RAM usada y visible, y el disco del sistema de archivos que contiene tu `HOME`. Se calcula automáticamente al abrir.

> Crostini se detecta por la presencia de `/mnt/chromeos`, `/opt/google/cros-containers` o la variable `CROS_USER_ID_HASH`. Si no se encuentra, dice «Crostini no confirmado»; no es un error.

### Procesos
Hasta 200 procesos de `/proc`, ordenados por memoria residente (RSS). Solo lectura: **la aplicación no termina procesos.**

### Almacenamiento
![Almacenamiento](img/02-almacenamiento.png)

Recorre tu `HOME` sin ocultos, sin seguir enlaces simbólicos ni cruzar montajes, hasta 100.000 entradas. Si se alcanza el límite, lo indica («límite alcanzado: true») y el total es parcial. Lista los 50 archivos de 10 MiB o más. **Nunca borra nada.**

### Limpieza
![Limpieza](img/03-limpieza.png)

Estima el tamaño lógico de `~/.cache/pip`, `~/.cache/uv` y `~/.cache/thumbnails`. Es una estimación: lo que se libere de verdad lo decide cada herramienta. Las miniaturas son solo informativas.

Hay dos acciones, ambas con confirmación:

| Botón | Comando exacto | Efecto |
| --- | --- | --- |
| **Podar caché uv** | `uv cache prune` | `uv` elimina lo que considera innecesario |
| **Vaciar caché pip** | `python3 -m pip cache purge` | Vacía toda la caché de `pip`; los paquetes instalados no se tocan, pero habrá que volver a descargar al instalar |

![Confirmación](img/04-confirmacion.png)

El diálogo muestra el comando; **Cancelar** es la respuesta predeterminada y cerrar la ventana tampoco ejecuta nada. Si `uv` o `pip` no están instalados, el resultado lo dirá («No disponible…»). La limpieza se rechaza si ejecutas la aplicación como root.

### Paquetes
![Paquetes](img/05-paquetes.png)

Inventario `dpkg-query`, `dpkg --audit`, `apt-get -s check` y `apt-get -s autoremove`. Todo es simulación: **no instala, no elimina y no repara.** Puede tardar unos segundos en equipos modestos.

### Red
Interfaces (`ip -brief address`), rutas (`ip route`) y puertos en escucha (`ss -lntu`). Requiere `iproute2`.

### Desarrollo
![Desarrollo](img/06-desarrollo.png)

Busca en `PATH` `git`, `python3`, `uv`, `node`, `pnpm`, `docker`, `ollama`, `codex`, `claude`, `cargo`, `rustc` y `flatpak`. No ejecuta ninguna: solo comprueba que el archivo exista.

### Diagnóstico
Servicios de usuario fallidos (`systemctl --user --failed`), permisos de `HOME` y auditoría de paquetes.

### Historial
![Historial](img/08-historial.png)

Las últimas 100 limpiezas, de la más reciente a la más antigua, con marca de tiempo Unix. Archivo: `~/.local/state/chromeos-system-manager/activity.log`.

## Línea de comandos

| Opción | Qué hace |
| --- | --- |
| `--diagnose` | Resumen y diagnóstico en texto |
| `--scan` | Almacenamiento y cachés |
| `--version` | Imprime la versión |
| `--help` | Ayuda |

Una opción desconocida termina con código 2. Sin opciones se abre la interfaz.

```bash
chromeos-system-manager --scan > informe.txt   # revísalo antes de compartirlo
```

## Consejos para equipos modestos

- El análisis de **Almacenamiento** y **Paquetes** es el más lento; ejecútalo cuando lo necesites, no lo repitas.
- Si `HOME` tiene millones de archivos, el límite de 100.000 entradas evita cuelgues a costa de un total parcial.
- Tras vaciar `pip`, la siguiente instalación tardará más porque descarga de nuevo.
