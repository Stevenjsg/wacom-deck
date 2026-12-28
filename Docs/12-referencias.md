# Referencias y licencias

[English](en/12-references.md)

Proyectos que Wacom Deck usa o ha consultado. Wacom Deck se distribuye bajo GPL-3.0-or-later. Las licencias se comprobaron en su origen el 28 de diciembre de 2026.

## Programas y bibliotecas que usa

No se incluyen en este repositorio. Se instalan aparte.

| Proyecto | Para qué | Licencia |
| --- | --- | --- |
| [libevdev](https://gitlab.freedesktop.org/libevdev/libevdev) | Crear el teclado virtual y traducir los nombres de las teclas | MIT |
| [Quickshell](https://github.com/quickshell-mirror/quickshell) | Mostrar el mapa, los avisos y el editor | LGPL-3.0 |
| [Qt](https://code.qt.io/cgit/qt/qtdeclarative.git/) | Dibujar la interfaz en QML | LGPL-3.0 o GPL-3.0 |
| [Hyprland](https://github.com/hyprwm/Hyprland) | Conocer la ventana activa | BSD-3-Clause |
| [Python](https://github.com/python/cpython) | Leer y guardar los archivos TOML | PSF-2.0 |
| [jq](https://github.com/jqlang/jq) | Procesar el estado del servicio | MIT |
| [libwacom](https://github.com/linuxwacom/libwacom) | Nombres del catálogo de tabletas. Opcional | Permisiva, de tipo MIT |
| [Krita](https://github.com/KDE/krita) | Guardar la curva de presión y los clics. Opcional | GPL-3.0 |
| [Omarchy](https://github.com/omacom/omarchy) | Tomar los colores del tema activo. Opcional | MIT |

## Código consultado

| Proyecto | Qué se tomó | Licencia |
| --- | --- | --- |
| [Controlador Wacom de Linux](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) | Formato de los informes, orden de los eventos y fórmula de la posición del anillo | GPL-2.0-or-later |
| [Fichas de libwacom](https://github.com/linuxwacom/libwacom/tree/master/data) | Identificadores, número de teclas, diales y modos de cada modelo | Permisiva, de tipo MIT |
| [Entrada de Krita](https://github.com/KDE/krita/tree/master/libs/ui/input) | Formato de los perfiles de entrada | GPL-2.0-or-later |
| [Capturas de tabletas de linuxwacom](https://github.com/linuxwacom/wacom-hid-descriptors) | Controles que declaran una PTK670 y una CTL-4100 reales, para las pruebas | ODbL-1.0 |

Las tres primeras son compatibles con GPL-3.0-or-later. La ODbL se aplica a bases de datos. De las capturas solo se usan unos pocos valores y no se incluye ningún archivo.

## Ejemplos de Wacom

[wacom-device-kit-linux](https://github.com/Wacom-Developer/wacom-device-kit-linux) reúne ejemplos oficiales para programadores. Se han revisado las carpetas `Kernel Events` y `Wayland`. **No se ha copiado código.** El repositorio no tiene una licencia general, así que hay que mirar cada archivo.

| Archivos | Licencia | ¿Se pueden reutilizar aquí? |
| --- | --- | --- |
| `Kernel Events`: `event-log.c`, `pressure.c`, `find-leds.c` | MIT, según el README de la carpeta | Sí, conservando el aviso |
| `Kernel Events`: `devices.c`, `supported-event-types.c` | GPL-2.0-or-later, en el propio archivo | Sí, conservando el aviso |
| `Kernel Events`: `ioctl.c` | MIT según el README, pero basado en un artículo de Linux Journal | Mejor no, el origen no está claro |
| `Wayland`: `client.c` | Sin indicar | No sin permiso de Wacom |
| `GTK+` | GPL-2.0 según el README, y LGPL-2.0 en el archivo `COPYING` | Mejor no, los datos no coinciden |

### Comparación con el lector de Wacom Deck

Se compara con el lector evdev, el que usan la PTH-460, la PTK670 y la CTL-4100. La PTH-660 y la PTH-860 envían informes directos y completos.

| | Ejemplos `Kernel Events` | Wacom Deck |
| --- | --- | --- |
| Buscar la tableta | Abre todos los dispositivos con sudo y compara el nombre | Consulta `/proc/bus/input/devices` sin permisos y compara fabricante y producto |
| Interpretar los eventos | Muestra los números | Los convierte en teclas, anillo, diales y centro de cada modelo |
| Pérdida de eventos | No la detecta | Reinicia la lectura |
| Desconexión y suspensión | No las gestiona | Suelta las teclas y vuelve a conectar |
| Estado al empezar | `ioctl.c` consulta la posición y la presión actuales | Espera al primer cambio |
| Capacidades | `supported-event-types.c` enumera las teclas y ejes declarados | `wacom-deck devices` las compara con el catálogo |
| LED | Lee `status_led0_select` | Lee y escribe el mismo selector, y comprueba que corresponde a la tableta |

De la revisión salieron dos ideas. Contrastar el catálogo con las capacidades declaradas ya está hecho, con código propio. Consultar el estado al empezar queda pendiente.

## Antes de copiar código

1. Buscar la licencia en el archivo, en su carpeta y en la raíz. Sin licencia no se copia.
2. Comprobar que es compatible con GPL-3.0-or-later. MIT, BSD, LGPL-3.0 y GPL-2.0-or-later lo son. GPL-2.0 sin «o posterior» no lo es.
3. Conservar el aviso de copyright y anotar aquí el archivo y su origen.
