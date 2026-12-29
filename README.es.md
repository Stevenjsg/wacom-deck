# Wacom Deck

[English](README.md)

Wacom Deck configura las ExpressKeys y el Touch Ring de las tabletas Wacom Intuos Pro en Linux, para Hyprland sobre Wayland. Apoya el dedo en una tecla y un mapa en pantalla muestra qué hace cada control, sin salir del dibujo.

![Mapa de ExpressKeys, menú radial, monitor del lápiz y aviso del Touch Ring en Wacom Deck](Docs/resumen.png)

- **Perfiles por aplicación**, elegidos según la ventana activa y recargados al guardar.
- **Mapa en pantalla** de las ExpressKeys y aviso al cambiar de modo del anillo o de los diales.
- **[Menú radial](#menú-radial)** de dos a ocho acciones, con una tecla y el anillo.
- **[Editor gráfico](#editor-gráfico)** para los atajos, los modos del anillo y los tiempos.
- **[Monitor del lápiz](#monitor-del-lápiz)** con presión, inclinación y posición, e integración opcional con Krita.
- **[Zona activa](Docs/04-lapiz.md#zona-activa)** con la proporción de la pantalla, para que los trazos no salgan deformados.

**1.0.0-rc.4** · La Intuos Pro M PTH-660 USB es el modelo probado en Omarchy. El [catálogo de cinco modelos](Docs/06-modelos.md) incluye lectores experimentales para cuatro tabletas más y [Bluetooth en las PTH-660 y PTH-860](Docs/07-bluetooth.md). Se usa una tableta a la vez. Los modelos experimentales empiezan en observación.

> **Usado en una sola tableta.** El programa solo se ha usado en la Intuos Pro M (PTH-660) del autor, por USB y por Bluetooth. Por Bluetooth la tableta se apaga sola a veces ([INC-023](Docs/INCIDENCIAS.md#inc-023)). La compatibilidad con los demás modelos se basa en libwacom y en el controlador de Linux, con pruebas simuladas. Nadie la ha comprobado en una tableta real, así que puede fallar. Si tienes otro modelo, ejecuta `wacom-deck devices` y comparte el resultado en una [incidencia](https://github.com/Stevenjsg/wacom-deck/issues).

Wacom Deck es un proyecto independiente. No está afiliado a Wacom ni cuenta con su respaldo o patrocinio. Consulta [Marcas](#marcas).

## Primeros pasos

Consulta la [instalación del paquete de Arch](Docs/08-entrega.md) o, desde el código fuente con los [requisitos del servicio](#servicio-de-usuario), ejecuta lo siguiente en tu sesión gráfica.

```bash
./packaging/install-user.sh
wacom-deck devices
wacom-deck preview
wacom-deck edit
```

En la PTH-660 USB, abre Krita y apoya el dedo un segundo sobre una ExpressKey sin apretar. Al retirarlo, el mapa se oculta. Si faltan permisos, consulta [la regla de acceso](#permisos-usb). La instalación conserva los perfiles y el modo de salida. Para activar atajos en una instalación nueva consulta la [puesta en marcha](Docs/08-entrega.md#puesta-en-marcha-del-paquete).

## Idioma

La interfaz, los mensajes y el perfil inicial están en español y en inglés. Por defecto siguen el idioma de la sesión: español si empieza por `es` e inglés en otro caso. Para elegir uno, abre **Ajustes globales** en `wacom-deck edit` o edita `~/.config/wacom-deck/settings.toml`.

```toml
[ui]
language = "es"
```

Admite `auto`, `es` y `en`. El panel cambia al guardar. El servicio escribe su diario en el nuevo idioma después de reiniciarlo. `WACOM_DECK_LANG=en wacom-deck status` cambia el idioma de una sola orden. Los nombres de tus perfiles son tuyos y no se traducen.

## Editor gráfico

Busca **Wacom Deck** en el menú de aplicaciones o ejecuta `wacom-deck edit`. Elige un perfil para editar las ocho ExpressKeys, los cuatro modos del Touch Ring y los tiempos de espera. Con **+** puedes crear un perfil a partir del seleccionado. En **Prueba de lápiz** puedes comparar trazos con distintas curvas de presión sin modificar Krita. **Ajustes globales** permite cambiar los valores compartidos. Al guardar con Ctrl+S se valida el conjunto y se conserva una copia del archivo anterior en `~/.config/wacom-deck/backups/`.

Para guardar la curva o cambiar los clics derecho y central en el lienzo, cierra Krita y abre **Prueba de lápiz → Krita…**. [La integración](Docs/04-lapiz.md#guardar-en-krita) usa el perfil de entrada de Krita y también afecta al ratón. Requiere `pgrep` de procps-ng para comprobar que Krita está cerrado.

Consulta la [guía del editor](Docs/05-editor.md) para ver ejemplos de atajos, capturas y cómo recuperar una configuración anterior.

## Ajustes y recarga automática

Edita `~/.config/wacom-deck/settings.toml` y guarda el archivo. Si usas `XDG_CONFIG_HOME`, la carpeta está en `$XDG_CONFIG_HOME/wacom-deck`. El instalador conserva tus ajustes si el archivo ya existe. Puedes consultar la [plantilla con comentarios](packaging/settings.toml).

| Campo | Valor predeterminado | Efecto |
| --- | --- | --- |
| `expresskeys.hold_ms` | 1000 | Tiempo de contacto con una ExpressKey antes de abrir el mapa |
| `ring.hold_ms` | 500 | Tiempo de pulsación del centro para consultar el mapa por USB |
| `bluetooth.hold_ms` | 500 | Por Bluetooth, duración máxima de la pulsación del centro para cambiar de función. Al superarla aparece un [aviso para soltarlo](Docs/07-bluetooth.md#no-mantener-el-centro). Usa 1300 si no puedes instalar la [regla de udev](#permisos-usb) actualizada |
| `ring.notification_ms` | 1500 | Duración del aviso del modo del dial |
| `ui.language` | auto | [Idioma](#idioma) de la interfaz |
| `pen.enabled` | true | Permite la lectura del monitor del lápiz de Wacom Deck |
| `tablet.area` | hyprland | [Zona activa](Docs/04-lapiz.md#zona-activa): `hyprland` no cambia nada, `proportional` o `full` |
| `tablet.output` | auto | Pantalla de la zona activa |

Los tiempos son enteros positivos en milisegundos. Por ejemplo, para abrir el mapa en 0,7 segundos en todas las aplicaciones, cambia `hold_ms` a `700` dentro de `[expresskeys]`. Para cambiarlo solo en Krita, añade estas líneas al final de `~/.config/wacom-deck/profiles/krita.toml` si la sección aún no existe.

```toml
[expresskeys]
hold_ms = 700
```

Cada campo del perfil tiene prioridad sobre el global. El idioma y la zona activa solo son globales. Para personalizar el dial, escribe `hold_ms` o `notification_ms` en la sección `[ring]` existente, antes de `[[ring.modes]]`. Los perfiles antiguos que contienen `hold_ms = 500` en esa sección conservan ese valor. Elimina la línea si quieres heredar el ajuste global. Puedes añadir `[pen]` con `enabled = false` para pausar el monitor solo en esa aplicación. Esto no cambia el funcionamiento del lápiz en Krita.

- `wacom-deck settings` valida los archivos y muestra los ajustes globales en disco.
- `wacom-deck settings krita` muestra los ajustes efectivos de Krita en disco.
- `wacom-deck watch --json | jq --unbuffered '.settings'` permite ver los ajustes que aplica el servicio al cambiar de ventana.

El servicio y el monitor de ExpressKeys detectan cambios al guardar. Los tiempos se aplican al siguiente gesto o aviso. Si hay un error, se conserva la última configuración válida en memoria. Consulta `journalctl --user -u wacom-deck.service -n 15` y corrige el archivo antes de reiniciar. En el arranque se necesita una configuración válida.

## Aviso del Touch Ring

![Vista previa del segundo modo del anillo en Krita](Docs/touch-ring.png)

Con el teclado Rust activo, pulsa brevemente el centro. Al soltar, el panel muestra durante 1,5 segundos la aplicación, la función y el número de modo. Otra pulsación actualiza el aviso. Mantén el centro 500 ms en Krita para ver el mapa sin cambiar de modo. El mapa tiene prioridad sobre el aviso.

- `wacom-deck preview --ring` muestra los cuatro modos de Krita sin enviar teclas ni acceder a la tableta. Admite otra clase después de `--ring` y la opción `--json` para inspeccionar las cuatro parejas de pulsación y liberación.
- `wacom-deck led` consulta el LED seleccionado por el controlador y los permisos del selector USB. Si indica «Solo lectura», Linux gestiona el LED y puede diferir del modo que indica el panel. El servicio solo intenta sincronizar el LED si ya tiene permiso de escritura y el teclado Rust está activo.

Después de actualizar los binarios y el panel, activa la nueva versión una vez en tu sesión con `systemctl --user restart wacom-deck.service wacom-deck-panel.service`. El reinicio devuelve los perfiles al primer modo. Consulta las [pruebas del Touch Ring](Docs/03-desarrollo.md#pruebas-de-la-fase-4).

## Menú radial

Una ExpressKey puede abrir un menú de dos a ocho acciones. Mantén la tecla, elige con el Touch Ring y suelta. El centro cancela. Actívalo en **Menú radial** dentro de `wacom-deck edit` y míralo sin tableta con `wacom-deck preview --menu`. Consulta la [guía](Docs/09-menu-radial.md).

## Monitor del lápiz

Con la PTH-660 conectada por USB, ejecuta `wacom-deck pen --panel` y dibuja en Krita. El panel muestra la presión de 0 a 8191 y en porcentaje, la posición, la inclinación, la distancia, el contacto, la goma y los botones laterales. Ciérralo con Ctrl+C en la terminal de origen.

- `wacom-deck pen --panel --demo` reproduce una prueba breve sin tableta.
- `wacom-deck pen` muestra las lecturas en la terminal.
- `wacom-deck pen --json` emite una muestra por línea cuando cambian los datos.

El monitor se inicia bajo demanda. Lee la señal directa sin modificar la curva ni los atajos de Krita. Consulta la [prueba del lápiz](Docs/04-lapiz.md) para identificar los botones 1 y 2.

## Panel flotante de ExpressKeys

![Mapa de Krita con contacto a la izquierda y pulsación a la derecha](Docs/expresskeys.png)

Con los ajustes predeterminados, apoya el dedo en una ExpressKey durante **1 segundo** sin apretar para abrir el mapa. Si lo retiras antes, se cancela la espera. La pulsación ejecuta el atajo de inmediato. Con el mapa abierto se ilumina el número al tocar y la fila completa al pulsar. Puedes pasar a otra tecla sin esperar de nuevo mientras mantengas el contacto. El mapa se retira al levantar el último dedo, salir de la aplicación con perfil o perder la conexión. Por USB, la pulsación larga del centro también abre el mapa. El anillo dibuja la posición del dedo. Cuando Rust emite los atajos, el centro del mapa indica el nombre y el número del modo activo.

Para ver una demostración de unos ocho segundos sin tableta, ejecuta `wacom-deck preview`. También admite una clase de ventana como `wacom-deck preview org.kde.krita`. Usa un perfil instalado y datos simulados sin cambiar el estado del servicio. Añadir `--json` imprime la muestra inicial sin abrir Quickshell.

Para iniciar el panel en una sesión ya abierta tras instalar los archivos, ejecuta

```bash
systemctl --user daemon-reload
systemctl --user start wacom-deck-panel.service
```

La unidad inicia el servicio de observación si hace falta. Abre Krita y apoya el dedo en una ExpressKey durante un segundo. El panel aparece en el lateral izquierdo del monitor activo. Comprueba que sigues pudiendo dibujar y que desaparece al retirar el dedo. Para consultar errores usa `journalctl --user -u wacom-deck-panel.service -b`. Para detener solo el panel, ejecuta `systemctl --user stop wacom-deck-panel.service`.

## Servicio de usuario

Para instalar o actualizar desde la raíz del proyecto, ejecuta `./packaging/install-user.sh` en la sesión gráfica, sin sudo. Requiere Cargo, Rust estable, libevdev con archivos de desarrollo, Python 3.11 o posterior, jq, Quickshell y systemd. El instalador compila en modo release, instala ambos binarios en `~/.local/bin`, copia el perfil de Krita si la carpeta de perfiles no contiene archivos TOML e instala el servicio y el [panel](packaging/systemd/wacom-deck-panel.service) como dos unidades de usuario. Los archivos QML están en `~/.local/share/wacom-deck/ui/`. No cambia los permisos del sistema.

Si ya está instalado y habilitado, puedes arrancarlo en la sesión actual con

```bash
systemctl --user daemon-reload
systemctl --user start wacom-deck.service
wacom-deck watch
```

Con `watch` en una terminal, cambia a Krita, mantén el dedo un segundo sobre una ExpressKey, gira el anillo y vuelve a la terminal. Busca las líneas del perfil Krita y después «Sin perfil» para la terminal. Ctrl+C cierra la consulta y deja el servicio activo.

| Comando | Resultado |
| --- | --- |
| `wacom-deck status` | Resumen de la ventana activa, conexión USB y modo. Al enfocar la terminal, su clase puede sustituir la de Krita. |
| `wacom-deck watch` | Cambios de foco, posición, contactos y modo en directo, sin repetir líneas consecutivas idénticas |
| `wacom-deck status --json` | Una instantánea completa |
| `wacom-deck watch --json` | Una línea JSON por cambio para un cliente gráfico |
| `journalctl --user -u wacom-deck.service -b` | Errores de conexión e inicio |
| `systemctl --user disable --now wacom-deck-panel.service wacom-deck.service` | Detiene ambas unidades y desactiva el inicio automático |

## Emisor de atajos de la PTH-660

En una instalación que ya utiliza `~/.local/bin/wacom-pad-krita`, la primera ejecución del servicio es de solo lectura. Para pasar a Rust, conecta la tableta por USB, suelta los controles y ejecuta en una terminal de Hyprland sin sudo

```bash
wacom-deck output rust
wacom-deck status
```

El estado debe indicar «Atajos · Rust (uinput)». En Krita, la primera posición del dial controla el tamaño del pincel. Una pulsación breve del centro avanza al soltar. Mantener el centro 500 ms permite consultar el mapa sin avanzar. El panel muestra el modo usado por el teclado virtual. Al cambiar de modo aparece el [aviso del Touch Ring](#aviso-del-touch-ring).

Para volver al emisor original ejecuta `wacom-deck output python`. El comando detiene el emisor nativo antes de recuperar Python. El servicio vuelve a observar la tableta. Evita lanzar el script antiguo manualmente mientras Rust emite teclas.

El cambio requiere la regla de acceso a uinput y la distribución US configuradas para el teclado virtual anterior. Consulta la [transición y comprobaciones](Docs/03-desarrollo.md#transición-desde-python). El instalador conserva el script existente. Python 3.11+ sigue siendo necesario al leer TOML.

Para modificar asignaciones edita `~/.config/wacom-deck/profiles/` (o la carpeta equivalente de XDG). El servicio recarga los archivos automáticamente. Puedes comprobar su validez con `wacom-deck profiles`. En modo Rust se actualizan tanto el mapa como las teclas. Al reiniciar el modo vuelve al primero. En modo de observación, los atajos siguen definidos en el script Python.

El lápiz conserva el flujo de entrada de Krita. Consulta el [ajuste de presión y botones](Docs/04-lapiz.md).

## Consultar y simular un perfil

Se necesitan Rust estable (edición 2024), Cargo, libevdev con archivos de desarrollo y Python 3.11 o posterior con tomllib. Ejecuta los comandos desde la raíz del proyecto.

```bash
cargo run --offline -- profiles Docs
cargo run --offline -- show org.kde.krita Docs/krita.toml
cargo run --offline -- simulate krita Docs +1 -1 center:100 70 0 4 center:600
```

El último ejemplo simula Deshacer, cambia al modo Zoom y avanza seis posiciones cruzando el cero. Después mantiene el centro 600 ms. La terminal imprime las acciones sin enviar teclas ni abrir una ventana.

| Evento | Efecto |
| --- | --- |
| `touch:3` / `leave:3` | Apoyar o retirar el dedo en la tercera ExpressKey sin pulsarla |
| `+1` / `-1` | Pulsar o soltar un botón del 1 al 8 |
| `0` … `71` | Indicar la posición absoluta del dedo en el anillo |
| `lift` | Levantar el dedo y descartar el giro parcial |
| `wait:1000` | Avanzar un segundo el reloj simulado sin cambiar el contacto |
| `center:100` | Pulsar el centro durante 100 ms simulados |
| `focus:otra` / `focus:krita` | Cambiar la clase activa |
| `reset` | Simular la desconexión y liberar los controles |

Cada simulación empieza en el primer modo. Para comprobar que se conserva al volver a Krita, ejecuta

```bash
cargo run --offline -- simulate krita Docs center:100 focus:otra +1 -1 focus:krita
```

Los comandos `profiles` y `show` aceptan un archivo o un directorio con perfiles TOML. Al omitir la ruta consultan `$XDG_CONFIG_HOME/wacom-deck/profiles` o, por defecto, `~/.config/wacom-deck/profiles`. No se crea esa carpeta automáticamente.

## Permisos USB

En Omarchy, si el monitor devuelve «Permiso denegado», instala una vez la [regla de udev](packaging/udev/70-wacom-deck.rules) desde la raíz del proyecto.

```bash
sudo install -m 0644 packaging/udev/70-wacom-deck.rules /etc/udev/rules.d/70-wacom-deck.rules
sudo udevadm control --reload-rules
```

Desconecta y vuelve a conectar la tableta por USB. En la sesión gráfica local activa ejecuta `cargo run --offline -- monitor krita Docs` sin sudo.

La regla usa `uaccess` para conceder a la sesión local activa lectura y escritura en la interfaz hidraw 00 de la PTH-660 USB (056a:0357), compartida por pad y lápiz. El monitor solo abre el dispositivo para lectura. La interfaz 02 de gestos queda fuera. Para las otras tabletas, la regla se limita a la interfaz 00 de la PTH-860 USB, dos productos Bluetooth y los nodos de pad evdev del catálogo. La regla es independiente de la configuración de Krita.

Para revertir el cambio elimina únicamente `/etc/udev/rules.d/70-wacom-deck.rules`, recarga las reglas y reconecta la tableta.

## Probar los sensores y el Touch Ring

Para simular el contacto, una pulsación y un cambio de modo, ejecuta

```bash
cargo run --offline -- simulate krita Docs touch:3 wait:1000 +3 -3 leave:3 center:100
```

Para observar la PTH-660 conectada por USB (056a:0357), ejecuta

```bash
cargo run --offline -- monitor krita Docs
```

El monitor requiere acceso de lectura al nodo hidraw del pad. Selecciona la interfaz por identificador y descriptor USB. Usa un perfil fijo y empieza en el modo 1, por lo que su modo puede diferir del script de Krita. No captura el dispositivo en exclusiva ni emite atajos. Para salir pulsa Ctrl+C. Tras desconectar la tableta hay que volver a iniciar el monitor.

1. Apoya el dedo un segundo en cada ExpressKey sin apretar. Comprueba que se imprime el mapa con un punto junto a la tecla tocada y sin flechas de teclado. Retira el dedo para ver «Ocultar mapa».
2. Pulsa la tercera ExpressKey. Deben aparecer las flechas de pulsación y liberación de KEY_E.
3. Gira tres posiciones en sentido horario en modo pincel. Debe aparecer KEY_RIGHTBRACE. Levanta el dedo y comprueba el sentido inverso.
4. Pulsa brevemente el centro para cambiar de modo. Mantenerlo pulsado 500 ms permite consultar el mapa sin cambiar de modo.

La salida de terminal permanece en el historial. El panel gráfico recibe los eventos del servicio.

## Probar la detección

En Linux con Rust estable y Cargo compatibles con la edición 2024, desde la raíz del proyecto, ejecuta

```bash
cargo run --offline -- devices
```

Salida de ejemplo

```text
Wacom Intuos Pro M Pad · 056a:0357 · /dev/input/event6
```

El número de evento puede cambiar al reconectar. El comando solo consulta `/proc/bus/input/devices`. Ver el pad en esta lista no garantiza permiso para leer sus eventos. Si no encuentra ninguno, lo indica y termina con éxito.

## Documentación

1. [Qué verá el usuario y cómo se comprobará](Docs/01-alcance.md)
2. [Arquitectura en Rust y comunicación con Quickshell](Docs/02-arquitectura.md)
3. [Plan de desarrollo, pruebas y migración desde Python](Docs/03-desarrollo.md)
4. [Presión, botones del lápiz y propuesta de editor](Docs/04-lapiz.md)
5. [Editor gráfico de perfiles y ajustes](Docs/05-editor.md)
6. [Propuesta de compatibilidad con varias tabletas](Docs/06-modelos.md)
7. [Bluetooth](Docs/07-bluetooth.md)
8. [Entrega y paquete de Arch](Docs/08-entrega.md)
9. [Menú radial](Docs/09-menu-radial.md)
10. [Publicación en AUR](Docs/10-aur.md)
11. [Informe de pruebas de mutación](Docs/11-pruebas-de-mutacion.md)
12. [Referencias y licencias](Docs/12-referencias.md)
13. [Perfil de referencia para Krita](Docs/krita.toml)

## Registro del proyecto

Al terminar cada petición, actualizar el [historial de cambios](Docs/CHANGELOG.md) con fecha y título. Si se detecta, investiga o resuelve un problema, actualizar también el [registro de incidencias](Docs/INCIDENCIAS.md). Cada documento existe en español y en [inglés](Docs/en/), y las dos versiones cambian a la vez. Los comentarios del código se escriben en español.

## Comprobar el proyecto

```bash
for prueba in tests/*.sh; do bash "$prueba" || exit 1; done
cargo fmt --all --check
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software /usr/lib/qt6/bin/qmltestrunner -input tests/qml
```

Las pruebas usan datos simulados y se pueden ejecutar sin tableta. Los textos nuevos de la interfaz se escriben en español dentro de `Lang.tr(...)`, con su traducción en `ui/Lang.qml`. `tests/i18n.sh` falla si falta alguna.

## Marcas

Wacom, Intuos y Touch Ring son marcas o marcas registradas de Wacom Co., Ltd. ExpressKey es una marca que Wacom usa con licencia. Krita, Hyprland y los demás nombres pertenecen a sus titulares. Aquí solo se usan para identificar los equipos y programas compatibles.

## Licencia

Wacom Deck se distribuye bajo la [GNU General Public License](LICENSE), versión 3 o cualquier versión posterior (`GPL-3.0-or-later`), sin ninguna garantía.

Los proyectos que usa o ha consultado, con sus licencias, están en [Referencias](Docs/12-referencias.md).
