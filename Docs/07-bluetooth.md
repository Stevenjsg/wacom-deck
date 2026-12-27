# Fase 7 · Bluetooth experimental

La PTH-660 (056a:0360) y la PTH-860 (056a:0361) comparten los perfiles USB. Empareja la tableta desde el sistema, actualiza la [regla udev](../README.md#permisos-usb) y reconecta la tableta. Desconecta el cable para probar Bluetooth. Al abrir el lector se prefiere USB si se encuentran los dos transportes del mismo modelo. Se procesa un solo pad cada vez.

```bash
wacom-deck devices
wacom-deck watch --json | jq --unbuffered '{transport,connected,read_only,profile,mode,buttons}'
wacom-deck pen --panel
```

Comprueba las ocho pulsaciones y liberaciones, el giro en los dos sentidos, el cambio de modo, la presión, la goma y los botones del lápiz. El mapa se consulta al pulsar una tecla o manteniendo el centro. No se simula el contacto capacitivo ni se escriben los LED. Apaga la tableta con una tecla pulsada y vuelve a conectarla con Krita en primer plano. El estado debe pasar por desconectado y recuperar el perfil sin teclas retenidas.

La emisión de atajos por Bluetooth requiere el modo nativo y autorización independiente, por ejemplo `touch "${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/enable-PTH-660-bluetooth"` y reiniciar el servicio. Retira ese archivo y reinicia para desactivarla. No la habilites hasta verificar el comportamiento de tu modelo.

## Pruebas sin tableta

```bash
cargo test --locked --offline -p wacom-deck-core --test bluetooth
WACOM_DECK_TRANSPORT=bluetooth wacom-deck preview --json
```

Los casos sintéticos se basan en el [controlador Wacom de Linux](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) y las fichas de libwacom. Los informes 0x80 y 0x81 agrupan datos del pad y el lápiz. El monitor toma la última muestra válida para pintar el panel. No guarda identificadores ni interviene en el trazo de Krita. Falta validar la detección del descriptor y la lectura de ambos modelos en hardware real.
