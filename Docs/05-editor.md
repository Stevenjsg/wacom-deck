# Editor de perfiles

[English](en/05-editor.md)

Abre **Wacom Deck** desde el menú de aplicaciones o ejecuta `wacom-deck edit`. La ventana mantiene el tema de Omarchy y funciona sin tener la tableta conectada.

![Editor de las ocho ExpressKeys de Krita](editor.png)

## Crear un perfil para otra aplicación

1. Abre la aplicación de destino. En Wacom Deck selecciona el perfil que quieras tomar como base y pulsa **+** junto al selector de aplicación. Si hay un borrador pendiente, guárdalo o descártalo primero.
2. Escribe un nombre nuevo. En **Añadir ventana…** elige la clase de la aplicación. La lista muestra clases de ventanas abiertas que aún no tienen perfil. Si no hay clases disponibles o falla la consulta a Hyprland, puedes escribirlas separadas por comas. Para identificarlas usa `wacom-deck watch` y enfoca la ventana.
3. Revisa las ocho teclas, los cuatro modos y los ajustes propios que se han copiado. Un atajo de Krita puede tener un efecto diferente en otra aplicación. Los campos que heredaban tiempos globales siguen heredándolos.
4. Pulsa **Crear perfil** o Ctrl+S. El nuevo perfil queda seleccionado y el servicio detecta el archivo. **Descartar** abandona el borrador sin escribir en disco. La creación no sustituye archivos existentes.

El editor genera el nombre del archivo a partir del nombre del perfil y añade un número si ya está ocupado. Si cambia el perfil de origen durante la edición, recarga y vuelve a preparar la copia. Para editar una instalación vacía necesitas al menos un perfil de partida. El instalador incluye el de Krita.

## Cambiar una asignación

1. Elige la aplicación en el selector de la izquierda. Los números corresponden a las teclas físicas de arriba abajo. El dibujo de la tableta resalta la tecla que estás editando.
2. En **ExpressKeys**, escribe el nombre que quieras ver en el mapa y el atajo de la aplicación. Por ejemplo, `Ctrl + Shift + Z` se guarda como `KEY_LEFTCTRL`, `KEY_LEFTSHIFT` y `KEY_Z`. También se admiten nombres de Linux como `KEY_F6`. Los atajos se escriben como texto. Los nombres de teclas se admiten en español y en inglés, sea cual sea el idioma de la interfaz.
3. Pulsa **Guardar** o Ctrl+S. El servicio recarga el perfil y conserva el modo del anillo si el perfil mantiene su nombre. Vuelve a enfocar Krita para probar la asignación.
4. Si necesitas modificar otro archivo, guarda o descarta antes el borrador actual. Puedes recorrer ExpressKeys, Touch Ring y Perfil sin perder los cambios. **Descartar** vuelve a la última lectura y **Recargar** lee de nuevo los archivos.

## Ajustar el anillo

![Edición de las cuatro funciones del Touch Ring](editor-ring.png)

El orden de los modos sigue los LED físicos desde abajo a la izquierda, en sentido horario. En **Touch Ring**, selecciona un campo para ver su cuadrante. Escribe una única tecla por sentido y un paso de 1 a 72. Un paso de 6 requiere recorrer seis posiciones para activar la tecla. Un valor mayor reduce el número de acciones por vuelta.

## Menú radial

En **Menú radial** puedes asignar a una ExpressKey un menú de dos a ocho acciones que se recorre con el anillo o los diales. Consulta la [guía del menú](09-menu-radial.md).

## Perfil y ajustes globales

En **Perfil** puedes cambiar el nombre, las clases de ventana y los tiempos de la aplicación. Para identificar una clase, ejecuta `wacom-deck watch` y enfoca la ventana deseada. Escribe las clases separadas por comas. Un campo de tiempo vacío hereda el global. Para el monitor del lápiz, elige la opción Global si quieres heredar su estado.

En **Ajustes globales** se editan los cuatro tiempos en milisegundos, el estado del monitor del lápiz y el idioma de la interfaz. El archivo corresponde a [settings.toml](../packaging/settings.toml). Un perfil que tenga un valor propio seguirá usando ese valor. Los ajustes del monitor no modifican la presión de Krita.

## Zona activa

En **Zona activa** se elige qué parte de la tableta corresponde a la pantalla. **Mantener la proporción** evita que los trazos salgan deformados. El dibujo muestra la superficie que se aprovecha y debajo aparece la deformación, si la hay. La página comparte archivo con **Ajustes globales** y se aplica al guardar. Consulta la [guía del lápiz](04-lapiz.md#zona-activa).

## Prueba de lápiz

![Comparación de dos curvas con un trazo simulado en el tema claro](editor-presion.png)

Dibuja en el recuadro derecho y arrastra el punto de la izquierda para ver cómo cambia el grosor del mismo trazo. Mover el punto hacia arriba aumenta la salida para esa presión. **Lineal** iguala entrada y salida. **Referencia** recupera el punto inicial. **Borrar trazos** mantiene la curva de prueba.

El encabezado indica si Qt recibe el lápiz o el ratón. Con el ratón, arrastra hacia arriba para simular más presión. Los porcentajes muestran la última muestra. La prueba conserva en memoria hasta 4096 muestras recientes y las descarta al salir de la pestaña. Funciona independientemente del monitor USB.

La referencia procede de la curva global guardada en Krita cuando su formato es compatible. La línea de color representa la propuesta y la línea fina conserva la referencia. La simulación interpola entre puntos con rectas. El resultado en un pincel de Krita puede variar. [Detalles y prueba física](04-lapiz.md#prueba-de-presión-en-el-editor).

## Guardar los cambios del lápiz en Krita

Pulsa **Krita…** en la prueba de lápiz. La presión y los botones tienen controles de guardado y de restauración independientes. Cierra Krita antes de usarlos. Si Krita estaba abierto cuando iniciaste el editor, pulsa **Recargar** y comprueba la propuesta antes de aplicarla.

![Ajustes de Krita, con la curva y ambos selectores de clic](editor-krita.png)

**Aplicar curva** actualiza la sensibilidad global de Krita. **Crear y activar copia** selecciona un nuevo perfil de entrada con las acciones elegidas. **Deshacer** recupera el último valor de la sección correspondiente. La [guía del lápiz](04-lapiz.md#guardar-en-krita) explica la relación con el ratón, los archivos y la recuperación.

## Guardado y recuperación

El editor prepara los cambios en un archivo temporal y Rust valida el conjunto con el mismo lector que emplea el servicio. Se comprueban los códigos de tecla, los tiempos, los cuatro modos, las clases y los nombres duplicados. Si el archivo cambió externamente, se cancela el guardado. Conserva una copia de tu propuesta antes de descartar el borrador y recargar.

Antes de reemplazar un archivo existente se guarda una copia en `~/.config/wacom-deck/backups/` con un prefijo de tiempo. Si personalizaste `XDG_CONFIG_HOME`, busca `wacom-deck/backups/` dentro de esa carpeta. Para restaurar, conserva primero el archivo actual y copia el contenido de la versión elegida en el archivo correspondiente. Comprueba el resultado con `wacom-deck profiles`.

El editor conserva los comentarios y los campos sin cambios de las plantillas. Para sintaxis TOML no convencional, como tablas en línea o valores multilínea, puede rechazar la edición si no consigue reproducir el resultado sin pérdida. No escribe a través de enlaces simbólicos.

## Comprobaciones y alcance

- `bash tests/editor.sh` trabaja en una carpeta temporal. Comprueba la lectura de la referencia de presión, la creación, las copias, los cambios externos, la herencia y el rechazo de rutas no válidas, teclas desconocidas y clases duplicadas.
- `tests/qml/tst_editor.qml` comprueba la edición con teclado, la selección del nuevo perfil, el descarte y la prueba de presión.
- `bash tests/krita.sh` verifica el guardado y la restauración en archivos temporales. Simula el bloqueo cuando Krita está abierto y un cambio externo.
- Se ha probado la interfaz fuera de pantalla. Falta confirmar las acciones de ambos botones físicos y el resultado de la curva en un lienzo de Krita.
