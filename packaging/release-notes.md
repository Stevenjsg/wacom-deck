# Wacom Deck 1.0.0-rc.2

Mejora el uso de la Intuos Pro M (PTH-660) por Bluetooth.

- **Sin cortes al cambiar de modo.** Al pulsar el centro del anillo, el cambio de LED detenía los datos de la tableta cerca de un segundo, también los del lápiz. La regla de udev lo evita. Por Bluetooth el LED queda fijo y el modo se consulta en pantalla.
- **Mapa al apoyar el dedo.** El contacto con las ExpressKeys abre el mapa por Bluetooth igual que por USB.
- **Batería.** Se muestra en el mapa, en `wacom-deck status` y en `wacom-deck watch`.
- **Espera del centro por Bluetooth.** El nuevo ajuste `[bluetooth] hold_ms` está disponible en los ajustes globales, los perfiles y el editor.
- **Registro de cortes.** El servicio anota la actividad previa a cada desconexión.

## Al actualizar

Instala la regla `70-wacom-deck.rules` de esta versión y reconecta la tableta. Si tienes una copia antigua en `/etc/udev/rules.d`, tiene prioridad sobre la del paquete.

## Pendiente

La PTH-660 puede apagarse sola por Bluetooth y se está investigando. La PTH-860 y los demás modelos siguen sin probarse con una tableta real. Consulta `Docs/08-entrega.md` para instalar y comprobar la versión.
