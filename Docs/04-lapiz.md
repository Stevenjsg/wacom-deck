# Lápiz de la Intuos Pro M

[English](en/04-pen.md)

## Monitor de la fase 3

`wacom-deck pen --panel` muestra la señal de la PTH-660 USB en el borde derecho del monitor activo. La ventana deja pasar los clics y no solicita el foco. Se puede abrir en cualquier aplicación. Para comprobar el panel sin la tableta, usa `wacom-deck pen --panel --demo`.

![Panel del lápiz durante la simulación con el botón 1 activado](lapiz.png)

### Activar o pausar el monitor

Con el servicio activo, `wacom-deck pen` sigue el valor de `pen.enabled` de la ventana enfocada. Si es `false`, deja de leer el dispositivo y oculta el panel. Si vuelve a ser `true`, reanuda el monitor que estaba abierto. Esto no inicia el monitor por sí solo ni modifica la entrada de Krita. Para probarlo sin tableta, la simulación `--demo` permanece disponible.

Sin conexión al servicio, la herramienta usa el ajuste global al arrancar. El modo JSON con el servicio activo informa de las pausas y reanudaciones con líneas que incluyen `version` y `enabled`, sin coordenadas.

### Prueba en Krita

1. Conecta la tableta por USB y abre el panel sin `--demo`. En Krita abre un lienzo de prueba.
2. Acerca la punta sin tocar. Comprueba que el punto sigue el movimiento y que la presión está a cero. Inclina el lápiz en ambos ejes.
3. Dibuja con distintas presiones. La barra debe subir y volver a cero al levantar la punta. El porcentaje representa la presión de entrada antes de la curva de Krita.
4. Con el lápiz en el aire, pulsa los botones por separado. El **1** debe iluminarse al pulsar el botón más cercano a la punta y el **2** al pulsar el más alejado. Comprueba qué acción recibe Krita en cada caso.
5. Da la vuelta al lápiz y comprueba que aparece «Goma». Aleja el lápiz y verifica que desaparecen las coordenadas y se apagan los botones.
6. Vuelve a la terminal y pulsa Ctrl+C. El servicio de ExpressKeys y el dial sigue activo.

Si el panel indica que está reconectando, vuelve a conectar la tableta. Reintenta la lectura cada dos segundos. Para ver el error de apertura, usa `wacom-deck pen` en la terminal.

### Datos y asignaciones

El monitor abre en modo de lectura la misma interfaz USB que el pad. Selecciona informes de lápiz `0x10` de 27 bytes según el descriptor de la PTH-660. La presión va de 0 a 8191, la posición de 0 a 44800 en X y de 0 a 29600 en Y. La distancia es el valor bruto de 0 a 63, sin conversión a milímetros. Al perder las coordenadas válidas, el monitor borra la última posición y pone la presión a cero.

`wacom-deck pen --json` emite por la salida estándar los cambios de estado, incluidas las coordenadas. El servicio no guarda ni difunde los trazos. Los botones se identifican por código. Siguiendo la interpretación del [controlador Wacom de Linux](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c), la combinación de ambos bits se indica como código 3. Esto por sí solo no confirma la existencia de un tercer botón físico.

Los informes USB identifican el control pulsado. La acción depende de cómo la aplicación interprete el evento. El editor identifica los clics derecho y central sin asumir qué número físico corresponde a cada evento. Emitir otro atajo desde el servicio podría duplicar la acción.

## Zona activa

La tableta y la pantalla suelen tener proporciones distintas. La PTH-660 mide 224 × 148 mm y una pantalla de 16:9 es más alargada, así que usar toda la tableta ensancha los trazos un 17 %. En `wacom-deck edit`, la página **Zona activa** permite corregirlo:

- **La que tenga Hyprland** es la opción inicial y no cambia nada.
- **Mantener la proporción** usa el mayor rectángulo centrado con la forma de la pantalla. En el ejemplo, 224 × 126 mm.
- **Usar toda la tableta** aprovecha toda la superficie, aunque deforme los trazos.

En **Pantalla** puedes dejar la asignada en Hyprland o elegir otra. Si la elegida se desconecta, se usa la de Hyprland. La parte de la tableta que queda fuera sigue funcionando y lleva el puntero al borde de la pantalla.

```bash
wacom-deck area
```

Muestra la zona en uso, la pantalla y si los trazos se deforman. No necesita permisos ni cambia nada. El panel del lápiz dibuja también esa zona.

En `settings.toml` ocupa esta sección. `area` admite `hyprland`, `proportional` y `full`:

```toml
[tablet]
area = "proportional"
output = "auto"
```

El servicio aplica la zona al guardar, al conectar la tableta, al cambiar de pantallas y cuando Hyprland recarga su configuración. Cambia las opciones `output`, `active_area_size` y `active_area_position` de `input:tablet` en marcha, sin editar tus archivos. Al volver a la primera opción se recuperan tus valores. Si detienes el servicio, la zona sigue puesta hasta que ejecutes `hyprctl reload`. Las opciones que hayas fijado para un dispositivo concreto en Hyprland tienen prioridad sobre estas y `wacom-deck area` no las ve.

Las medidas proceden del controlador de Linux y de los descriptores de las tabletas, porque las fichas de libwacom las redondean.

## Configuración actual

El servicio de atajos procesa el informe de pad USB 0x11 y descarta los informes del lápiz. La punta, la presión, la inclinación, los botones laterales y la goma siguen la ruta normal del controlador a Hyprland y Krita. El teclado virtual se limita a las ExpressKeys y al anillo.

En esta instalación, Krita tiene seleccionado el perfil «Wacom Intuos Pro M» en `~/.local/share/krita/input/wacomintuosprom.profile`. La curva guardada en `~/.config/kritarc` es `0,0;0.4,0.58;1,1;`. El punto intermedio lleva el 40 % de presión de entrada al 58 % de salida de la curva global. El pincel seleccionado puede aplicar su propia respuesta.

Para ajustar ahora la curva global abre [Preferencias de la tableta](https://docs.krita.org/en/reference_manual/preferences/tablet_settings.html) en Configurar Krita. El probador de tableta permite comprobar la señal. Para cambiar las acciones de los botones que Krita reconoce, consulta los [ajustes de entrada del lienzo](https://docs.krita.org/en/reference_manual/preferences/canvas_input_settings.html).

## Prueba de presión en el editor

Abre `wacom-deck edit` y elige **Prueba de lápiz**. El editor toma la referencia del valor de `tabletPressureCurve` en la sección inicial de `kritarc`. Se admiten los extremos (0, 0) y (1, 1) y un punto intermedio opcional. Si el valor falta o el formato difiere, se indica que se está usando una referencia lineal. La propuesta temporal solo afecta a los trazos del recuadro.

1. Dibuja con poca y mucha presión. Comprueba que el encabezado indica «Lápiz», que varía la entrada y que el grosor responde. Si indica «Ratón · Simulación», Qt está entregando eventos de ratón y la altura del puntero simula la presión.
2. Mueve el punto de la curva y compara el trazo con **Lineal** y **Referencia**. El cálculo por tramos es orientativo.
3. Con la punta en el aire sobre el recuadro, pulsa por separado el botón próximo a la punta y el más alejado. Anota si Qt muestra «Derecho» o «Central» para cada uno. Contrasta el resultado con el probador de Krita antes de asociar una acción a cada botón.

## Guardar en Krita

1. Cierra todas las ventanas de Krita. En **Prueba de lápiz** pulsa **Krita…**. Si acabas de cerrar Krita, pulsa **Recargar** para leer los ajustes actuales.
2. **Aplicar curva** guarda el punto propuesto para la presión global de Krita. Se mantienen los extremos de la curva. El botón queda inactivo si la curva guardada no es compatible o si la propuesta ya está aplicada.
3. Los selectores **Clic derecho** y **Clic central** muestran las acciones del perfil activo. Puedes elegir desplazar el lienzo, cuentagotas, paleta emergente o dejar el clic sin asignar. **Crear y activar copia** prepara un nuevo perfil «Wacom Deck 1», «Wacom Deck 2», etc. Se conservan el perfil original, la punta, el teclado y las combinaciones con modificadores.
4. Abre Krita y usa un lienzo de prueba. Comprueba el nombre del perfil en los ajustes de entrada del lienzo, las dos acciones y la respuesta a la presión. Los clics sin modificadores afectan también al ratón. Wacom Deck no emite eventos adicionales.
5. Para volver atrás, cierra Krita y pulsa **Deshacer** en la sección correspondiente. Cada sección permite alternar entre el último ajuste aplicado y el anterior. Cambiar de perfil conserva la copia creada.

### Formato y recuperación

La integración se ha comprobado con archivos de la instalación nativa de Krita 6.0.5. Usa `currentInputProfile` y `tabletPressureCurve` en `~/.config/kritarc`. Lee perfiles de entrada en formato 6 de `~/.local/share/krita/input/` o `/usr/share/krita/input/`. Las copias se guardan en la primera ubicación. Se respetan `XDG_CONFIG_HOME` y `XDG_DATA_HOME`. El editor rechaza asignaciones desconocidas o duplicadas de esos clics.

Rust comprueba el proceso `krita` del usuario mediante `pgrep` antes de preparar el cambio y de nuevo al publicarlo. Evita arrancar Krita durante el guardado. Si cambian la curva, el nombre del perfil o su contenido desde la lectura, se requiere recargar. Los cambios se publican mediante un archivo temporal y renombrado. Las copias de recuperación están en `~/.config/wacom-deck/backups/krita/`. Cada archivo tiene el valor anterior en la primera línea y el aplicado en la segunda. **Deshacer** se habilita cuando el valor actual coincide con el último aplicado y el anterior es compatible.

Si has cambiado manualmente la configuración desde Krita, puedes volver a elegir el perfil original en los ajustes de entrada del lienzo. Para recuperar una curva anterior consulta los puntos de la primera línea del archivo de recuperación correspondiente.

El formato se contrastó con el [gestor de perfiles de Krita](https://github.com/KDE/krita/blob/master/libs/ui/input/kis_input_profile_manager.cpp) y la [serialización de atajos de Krita](https://github.com/KDE/krita/blob/master/libs/ui/input/kis_shortcut_configuration.cpp).
