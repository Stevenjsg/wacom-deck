# Fase 7 · Bluetooth experimental

[English](en/07-bluetooth.md)

La PTH-660 (056a:0360) y la PTH-860 (056a:0361) comparten los perfiles USB. Empareja la tableta desde el sistema, actualiza la [regla udev](../README.es.md#permisos-usb) y reconecta la tableta. Desconecta el cable para probar Bluetooth. Al abrir el lector se prefiere USB si se encuentran los dos transportes del mismo modelo. Se procesa un solo pad cada vez.

```bash
wacom-deck devices
wacom-deck watch --json | jq --unbuffered '{transport,connected,read_only,profile,mode,buttons}'
wacom-deck pen --panel
```

Comprueba las ocho pulsaciones y liberaciones, el giro en los dos sentidos, el cambio de modo, la presión, la goma y los botones del lápiz. En la PTH-660, apoya el dedo sin pulsar una ExpressKey durante el tiempo de `expresskeys.hold_ms`. Comprueba que se resalta la tecla correspondiente y que al retirar el dedo se oculta el mapa. El contacto por sí solo no genera atajos. Sigue disponible la consulta por pulsación. No se escriben los LED y el primero queda encendido. Apaga la tableta con una tecla pulsada y vuelve a conectarla con Krita en primer plano. El estado debe pasar por desconectado y recuperar el perfil sin teclas retenidas.

La emisión de atajos por Bluetooth requiere el modo nativo y autorización independiente, por ejemplo `touch "${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/enable-PTH-660-bluetooth"` y reiniciar el servicio. Retira ese archivo y reinicia para desactivarla. No la habilites hasta verificar el comportamiento de tu modelo.

## Verificar los atajos en Krita

`wacom-deck devices` muestra si el modelo tiene autorización en disco. Después de crear o retirar el marcador, ejecuta `systemctl --user restart wacom-deck.service` y comprueba la salida activa con `wacom-deck status`. Debe indicar «Atajos · Rust (uinput)». Si se indica «Solo lectura», los giros no envían teclas aunque cambie el LED de la tableta.

Con el perfil de ejemplo, enfoca el lienzo y gira para cambiar el tamaño del pincel. Pulsa y suelta el centro para pasar a Zoom y gira en ambas direcciones. Una pulsación de `bluetooth.hold_ms` (500 ms) o más no cambia de función. El usuario confirmó el cambio de tamaño, el aviso de Zoom y el giro en ese modo en la PTH-660 por Bluetooth ([INC-022](INCIDENCIAS.md#inc-022)). Rotación y capas se han comprobado por simulación.

## No mantener el centro

Mantener el centro del anillo unos tres segundos inicia el emparejamiento y la PTH-660 cierra la conexión ([INC-023](INCIDENCIAS.md#inc-023)). Es una función de la tableta y Wacom Deck no la puede desactivar. Por eso el centro mantenido no abre el mapa por Bluetooth. En su lugar aparece **Suelta el centro**, con cualquier ventana enfocada. Para ver el mapa, apoya el dedo en una ExpressKey.

El aviso sale tras `bluetooth.hold_ms` y nunca después de 1,5 s. Por USB, mantener el centro sigue abriendo el mapa.

## Usarla al conectar

La PTH-660 se apaga sola unos 17 segundos después de conectar si no recibe ninguna señal. Se ha medido dos veces. Acerca el lápiz en cuanto conecte. En una sesión bastó para mantenerla conectada.

Después, [Wacom documenta](https://101.wacom.com/UserHelp/en/Wireless_Bluetooth-IntuosPro_Full.htm) que se apaga tras 15 minutos sin usar el lápiz. Se ha medido una vez, con el lápiz y las teclas en reposo. Vuelve a encenderla para continuar.

## LED fijo por Bluetooth

Al pulsar el centro, Linux avanza el LED con una orden a la tableta. Por Bluetooth esa orden interrumpe los informes del pad y del lápiz cerca de un segundo. La [regla de udev](../packaging/udev/70-wacom-deck.rules) desactiva el avance automático en los dos modelos Bluetooth. El LED no indica el modo. La función activa se consulta en el aviso y en el mapa. La regla se aplica al conectar la tableta, no a una conexión ya abierta. Para comprobarla:

```bash
cat /sys/class/leds/*::wacom-0.1/trigger | grep -o '\[.*\]'
```

Debe mostrar `[none]`. Si muestra el nombre del LED, instala la regla actualizada como indica el [README](../README.es.md#permisos-usb) y reconecta. Mientras tanto, `hold_ms = 1300` en `[bluetooth]` permite cambiar de modo, pero no evita el corte de los datos del lápiz.

## Batería y apagado

El byte 284 de cada informe contiene el porcentaje y el bit de carga. El mapa muestra el valor en el pie y lo resalta con un 20 % o menos sin cargar. También aparece en `wacom-deck status` y `wacom-deck watch`. No hay dato hasta recibir el primer informe tras conectar. Por USB no se muestra.

Si la tableta se apaga sola, consulta la actividad previa al corte con `journalctl --user -u wacom-deck.service -g "Bluetooth interrumpido"`. Con el servicio en inglés, busca "Bluetooth interrupted". La investigación sigue en [INC-023](INCIDENCIAS.md#inc-023).

## Pruebas sin tableta

```bash
cargo test --locked --offline -p wacom-deck-core --test bluetooth
WACOM_DECK_TRANSPORT=bluetooth wacom-deck preview --json
```

Los casos sintéticos se basan en el [controlador Wacom de Linux](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) y las fichas de libwacom. Los informes 0x80 y 0x81 agrupan datos del pad y el lápiz. El monitor toma la última muestra válida para pintar el panel. No guarda identificadores ni interviene en el trazo de Krita. El 27 de diciembre de 2026 se confirmó el descriptor de la PTH-660 por Bluetooth en hardware real. Tras resolver [INC-020](INCIDENCIAS.md#inc-020), el servicio ya puede abrir el pad. La corrección posterior a la candidata lee el contacto en el byte 283 y la pulsación en el 282. El usuario confirmó la aparición del mapa en [INC-021](INCIDENCIAS.md#inc-021). Sigue pendiente verificar una a una las ocho teclas. La PTH-860 sigue pendiente de prueba física.
