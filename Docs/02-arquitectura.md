# Arquitectura en Rust

[English](en/02-architecture.md)

## Componentes

El repositorio usa un espacio de trabajo de Cargo. Hoy existen tres paquetes.

| Paquete | Responsabilidad actual | Evolución prevista |
| --- | --- | --- |
| `crates/core` | Identificar el pad, validar perfiles y calcular acciones de botones y anillo | Procesar eventos reales traducidos por el servicio |
| `crates/cli` | Detección, simulación, monitor USB, estado y suscripción | Solicitar el mapa al servicio |
| `crates/daemon` | Observar el foco y la tableta y publicar su estado | Coordinar la migración de atajos |

El panel QML de Quickshell podrá cerrarse sin perder el estado. La salida uinput del diagrama se abre al activar Rust con el selector de emisor.

```text
Pad ─ hidraw/evdev ┐
Hyprland ── IPC ──┼──► wacom-deckd ──► uinput ──► aplicación activa
Perfiles TOML ────┘         │
                            └── socket Unix ──► Quickshell y CLI
```

## Decisiones de diseño

- El [catálogo de modelos](06-modelos.md) valida bus, fabricante y producto. El lector hidraw interpreta los informes USB y Bluetooth de las PTH-660 y PTH-860. Para otros modelos se lee el nodo de pad evdev. El sistema conserva el control del trazo y la superficie táctil.
- El servicio compara CLOCK_BOOTTIME y el reloj monotónico al leer la entrada y el foco. Si detecta una suspensión, renueva las conexiones y cancela los gestos en curso.
- **Aplicación activa.** El servicio abre primero `.socket2.sock` para los eventos `activewindow` y `activewindowv2` de [Hyprland](https://wiki.hypr.land/ipc/). Después consulta `j/activewindow` en `.socket.sock` y extrae la clase y la dirección con jq. Un cambio de clase cancela la entrada de inmediato. Dentro de la misma clase solo la cancela una dirección distinta. El título se descarta. Al perder la conexión, liberar teclas y suspender las asignaciones hasta recuperar el foco conocido.
- **Perfiles.** Leer TOML desde `~/.config/wacom-deck/profiles/`. Validar clases únicas, botones 1 a 8, códigos conocidos, cuatro modos y pasos positivos. Si falla una recarga, conservar el último perfil válido y explicar el error.
- **Salida.** Usar [libevdev y uinput](https://docs.kernel.org/input/uinput.html) para emitir las teclas. El descriptor anuncia teclas alfanuméricas y todos los códigos de los perfiles. Cada EV_KEY va seguido de SYN_REPORT. Mantener un contador por tecla compartida entre combinaciones. Liberar en orden inverso al soltar, perder foco o desconectar.
- **Interfaz.** Dibujar el mapa con [Quickshell](https://quickshell.org/docs/v0.2.1/types/Quickshell.Wayland/WlrLayershell/) en una capa sin foco de teclado, sin reservar espacio y con región de entrada vacía. Aplicar los colores y tamaño de texto de Omarchy.
- **Ejecución.** Empezar con un único bucle que ordene eventos y temporizadores. Evaluar Tokio al integrar varios descriptores y clientes. Ejecutar el servicio como usuario.

## Motor disponible

`Profiles::load` valida un conjunto completo antes de publicarlo. `Engine::focus` recibe una clase explícita y selecciona el perfil por coincidencia completa sin distinguir mayúsculas. Cada perfil recuerda su modo por nombre durante la vida del motor. `Engine::reload` conserva la configuración y las pulsaciones si hay un error. Si cambian las asignaciones activas, devuelve las liberaciones de las teclas anteriores. Al cambiar únicamente los tiempos conserva las pulsaciones, los plazos en curso y el modo del perfil.

El lector temporal `decode.py` se incluye en el binario y usa Python 3.11+ con tomllib en modo aislado para decodificar cada archivo y comprobar la estructura. Solo se ejecuta al cargar o recargar. Rust comprueba las reglas de los perfiles y consulta libevdev para validar los códigos. Queda pendiente sustituir el adaptador por Serde y toml cuando se disponga de las dependencias de Cargo.

Cada archivo debe seguir la estructura de [krita.toml](krita.toml). Los nombres y las clases deben ser únicos. Cada botón necesita al menos una tecla válida sin repeticiones. El centro usa BTN_8 y un umbral positivo en milisegundos. Los cuatro modos admiten pasos de 1 a 72 posiciones.

El consumidor del motor debe procesar en orden las acciones devueltas por cada llamada, incluidas las de cambio de foco, recarga y desconexión. Tras `center_down` hay que llamar a `tick` al cumplirse el umbral con el mismo reloj monotónico y a `center_up` al soltar. Una liberación tardía sin temporizador tampoco avanza el modo.

## Ajustes y recarga

El servicio y el monitor leen [settings.toml](../packaging/settings.toml) junto a la carpeta `profiles`. Los parámetros de cada perfil prevalecen campo a campo. Cuando falta un ajuste se hereda el global y, en su defecto, el valor de fábrica. El lector rechaza campos desconocidos, tiempos fuera del intervalo de 1 a 2147483647 ms y valores de `pen.enabled` distintos de los booleanos TOML.

Un hilo comprueba los metadatos cada 250 ms. Tras dos lecturas estables valida todos los archivos y vuelve a comprobarlos antes de entregar el conjunto al motor. Esto cubre tanto la edición directa como el reemplazo mediante renombrado. Una configuración inválida se registra en el diario y la anterior sigue en uso. Si una nueva asignación requiere códigos adicionales, se prepara el teclado virtual de reemplazo antes de liberar las teclas del anterior. El cambio de tiempos por sí solo conserva el teclado existente.

## Idioma

Los textos originales están en español, con su traducción al inglés al lado. `crates/core/src/lang.rs` decide el idioma una vez por proceso: `WACOM_DECK_LANG`, después `ui.language` y después `LC_ALL`, `LC_MESSAGES` o `LANG`. Lee el ajuste sin validar el archivo, para que los errores de configuración también salgan en el idioma elegido. Los comandos pasan `WACOM_DECK_LANG` a Python, a Quickshell y a los scripts.

El singleton `Lang` traduce la interfaz. El servicio publica `language` en su estado con el ajuste vigente y `Feed.qml` lo aplica, así que el panel cambia sin reiniciar. `ui/qmldir` debe enumerar todos los tipos de la carpeta: con una lista incompleta Quickshell no carga la interfaz, aunque las pruebas Qt sí.

## Contacto y pulsación en USB

El descriptor local de 056a:0357 contiene un informe de nueve bytes con identificador `0x11`. El byte 1 representa pulsaciones y el 2 representa contactos capacitivos. El bit bajo del byte 3 indica el botón central. El byte 4 contiene el estado de contacto del anillo en su bit alto y la posición en los siete bits restantes. Los índices empiezan en cero. Los demás informes se descartan.

`PadReport::decode` normaliza la posición con `(71 - raw + 13) % 72`. La fórmula sigue el ajuste de Linux para este producto. Véanse las [definiciones HID](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.h) y la función [wacom_wac_pad_event](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c).

El motor registra cada contacto de inmediato en `buttons[].touched`. Para abrir el mapa, una misma ExpressKey debe mantener el contacto durante `expresskeys.hold_ms` (1000 ms por defecto). Cada tecla tiene su propio plazo. Los informes repetidos no lo reinician y retirar el dedo antes de tiempo lo cancela. Una vez abierto por contacto, el mapa permanece visible mientras haya algún dedo apoyado. Por USB, mantener el centro durante `ring.hold_ms` (500 ms por defecto) también abre el mapa. Por Bluetooth no lo abre: tras `bluetooth.hold_ms`, con un máximo de 1500 ms, el estado publica `center_warning` y el panel pide soltarlo. El aviso no depende del perfil.

`Engine::deadline` indica el próximo vencimiento. El servicio y el monitor llaman a `tick` aunque no lleguen nuevos informes USB. El contacto por sí solo no activa un atajo. El monitor usa la misma fuente para los botones y el anillo para evitar duplicar eventos. La lectura USB se comprobó en la sesión gráfica.

## Estado del anillo

Mientras Python emite los atajos, el modo que observa Rust puede diferir del real. Con la salida nativa, el mismo motor selecciona las teclas y proporciona la etiqueta y el número de modo al panel. Contar pulsaciones desde dos procesos independientes puede desincronizarlos si uno se reinicia.

El script actual usa 72 posiciones por vuelta. Calcular el desplazamiento más corto con `(actual - anterior + 36).rem_euclid(72) - 36` en enteros con signo. Así, pasar de 71 a 0 suma una posición. Ignorar saltos superiores a 12 y acumular el resto hasta completar un paso. Reiniciar el acumulador al levantar el dedo, cambiar de modo o cambiar de perfil. Confirmar estos valores con eventos reales antes de activar la salida.

Para el centro, distinguir reposo, pulsación pendiente y mapa visible. Soltar desde el estado pendiente avanza el modo. Soltar con el mapa visible solo lo cierra. El cambio de foco cancela ambos estados.

## Servicio y comunicación

`wacom-deckd` se inicia con `graphical-session.target`. Usa `HYPRLAND_INSTANCE_SIGNATURE` o, si no está disponible, la única sesión con socket de eventos bajo `$XDG_RUNTIME_DIR/hypr/`. Si hay varias candidatas sin firma válida, espera. Una pérdida de conexión con Hyprland suspende la selección de perfil. Una desconexión USB cancela contactos, pulsaciones y temporizadores. Ambas conexiones se reintentan por separado cada dos segundos.

Los lectores de USB e IPC envían mensajes a un único bucle que mantiene el estado y gestiona los temporizadores del centro y de las ExpressKeys. El pad se abre siempre en modo lectura. La unidad invoca `wacom-deckd --session`. Si existe el marcador `native` junto a la carpeta de perfiles, el servicio crea el teclado virtual con libevdev tras comprobar que no haya otro con el mismo nombre. Solo entonces anuncia `read_only: false`. Si falla una escritura, el proceso devuelve un error y destruye el teclado. Al salir del perfil o desconectar el pad, las teclas pendientes se liberan. Sin marcador o en una ejecución manual sin --session, se descartan las acciones del teclado. Los perfiles se cargan al arrancar y se recargan al guardar. Cambiar de emisor de atajos sí requiere reiniciar el servicio.

El socket Unix `$XDG_RUNTIME_DIR/wacom-deck.sock` tiene permisos 0600. Acepta hasta 64 lectores. No requiere petición inicial. Cada cliente recibe el estado completo en una línea JSON al conectar y tras cada cambio. Si se desconecta o no consume los datos a tiempo, puede volver a conectarse. El archivo `wacom-deck.lock` evita que otro proceso del servicio retire un socket activo.

| Campos del protocolo v1 | Significado |
| --- | --- |
| `version`, `read_only` | Versión 1. read_only vale true en observación y false con el teclado nativo |
| `language` | `es` o `en`, según `ui.language` |
| `hyprland`, `class`, `focus_id` | Conexión al compositor, clase activa y contador de cambios de foco. La dirección y el título quedan fuera del socket. |
| `connected`, `position`, `center` | USB conectado, posición 0 a 71 o null, pulsación del centro |
| `center_warning` | true si el centro lleva demasiado tiempo pulsado por Bluetooth, incluso sin perfil |
| `battery` | Objeto con `percent` y `charging` por Bluetooth, o null si no hay dato |
| `settings` | Valores efectivos de `expresskeys`, `ring`, `bluetooth` y `pen` para la ventana activa, o los globales sin perfil |
| `menu` | Menú radial abierto, con `items` y `selected` desde 1 o `null` sin elección. Vale `null` cuando está cerrado. En `buttons[]`, `menu` indica la tecla que lo abre |
| `profile`, `mode`, `total`, `label` | Perfil, número de modo empezando en 1, total y función actual |
| `clockwise`, `counterclockwise` | Códigos de tecla previstos para cada sentido |
| `map_visible`, `buttons` | Visibilidad solicitada del mapa y lista de botones con número, nombre, teclas, contacto y pulsación |

Sin perfil se publica `profile: null`, `mode: null`, una lista de botones vacía y el mapa oculto. Los eventos del teclado físico quedan fuera del protocolo.

## Panel de ExpressKeys

La unidad wacom-deck-panel.service ejecuta Quickshell de forma independiente de la barra de Omarchy. El archivo ui/shell.qml lee el socket con SplitParser y reintenta cada dos segundos. Feed.qml filtra los mensajes de la versión 1. Solo admite un mapa visible con ocho botones, perfil, compositor y tableta conectados. Conserva la última imagen durante la desaparición de 105 ms.

Overlay.qml selecciona el monitor enfocado y utiliza una capa sin reserva de espacio, con región de entrada vacía y sin foco de teclado. Observa los colores de Omarchy y el tamaño de letra de shell.toml. Deck.qml dibuja el mapa sin depender de Wayland. La vista previa usa el mismo componente y el serializador de Rust compartido por la CLI y el servicio.

## Aviso del modo y LED

`Feed.qml` compara dos estados consecutivos del teclado Rust. Si el centro pasa de pulsado a libre y el modo cambia dentro del mismo perfil, clase y `focus_id`, muestra `RingNotice.qml` durante `ring.notification_ms` (1500 ms por defecto). El mapa tiene prioridad. Un cambio de ventana, una desconexión o el paso a observación cancelan el aviso. La primera muestra del socket y los giros del dial no disparan el temporizador.

La PTH-660 USB de prueba expone cuatro LED y el selector `wacom_led/status_led0_select` de la interfaz del pad. Se utiliza este [atributo de compatibilidad del kernel](https://docs.kernel.org/admin-guide/abi-testing.html) para seleccionar índices de 0 a 3 sin modificar el brillo. Se resuelve la ruta de sysfs al conectar para evitar depender de un número hidraw fijo. Si no está disponible o faltan permisos, la pantalla sigue funcionando.

El [controlador Wacom](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) puede avanzar el LED al pulsar el centro. Rust decide el modo al soltarlo. Con permiso de escritura, un hilo independiente comprueba el selector al activar un perfil, al reconectar y al soltar el centro, incluso tras una consulta larga. Solo escribe si difiere del modo activo. Los giros del anillo no provocan escrituras. El modo de observación y las vistas previas no controlan los LED. Por Bluetooth la regla de udev desactiva el avance automático y el LED queda fijo, porque cada cambio interrumpe los informes cerca de un segundo ([INC-022](INCIDENCIAS.md#inc-022)).
