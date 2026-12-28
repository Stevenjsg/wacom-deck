# Wacom Deck 1.0.0-rc.4

*English version below.*

Interfaz y documentación en español e inglés, cinco fallos corregidos y muchas más pruebas automáticas.

> **Usado en una sola tableta.** El programa solo se ha usado en una Intuos Pro M (PTH-660), por USB y por Bluetooth. Los demás modelos solo se han comprobado con pruebas simuladas y pueden fallar.

### Novedades desde la rc.3

- **Español e inglés.** Están en los dos idiomas el editor, los paneles, la línea de comandos, el servicio, los scripts de instalación, el perfil inicial y toda la documentación. Se sigue el idioma de la sesión o se elige en **Ajustes globales** del editor.
- **Mensaje de desconexión.** Al quitar el cable, `wacom-deck pen` y `wacom-deck monitor` muestran «Tableta desconectada» en lugar de un error del sistema.
- **Avisos en los README.** Indican que el programa solo se ha usado en una PTH-660 y que es un proyecto independiente de Wacom.

### Fallos corregidos

- **Editor.** Al cambiar un valor se borraba su comentario si contenía comillas ([INC-026](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/INCIDENCIAS.md#inc-026)).
- **Monitor del lápiz.** `wacom-deck pen` podía tardar en pausarse o reanudarse desde los ajustes, y quedarse colgado al cerrarse. Comprobado en la PTH-660 por USB ([INC-028](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/INCIDENCIAS.md#inc-028)).
- **Perfiles.** Un perfil clásico con tipos incorrectos mostraba un error interno. Ahora indica el campo que hay que corregir ([INC-027](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/INCIDENCIAS.md#inc-027)).
- **Anillo de la PTH-460.** Con una tecla pulsada, levantar el dedo del anillo podía emitir atajos o ejecutar una acción del menú radial sin elegirla. Falta comprobarlo en una tableta real ([INC-024](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/INCIDENCIAS.md#inc-024)).
- **Publicación.** El script comprueba todas las sumas antes de subir nada a GitHub ([INC-025](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/INCIDENCIAS.md#inc-025)).

### Pruebas

Se introdujeron errores en el código a propósito para ver si las pruebas los detectaban, y se cubrieron los ocho huecos importantes que aparecieron. De ahí salieron los cinco fallos anteriores. Pasan 137 pruebas de Rust en cada idioma, 46 comprobaciones de la interfaz y nueve scripts. El [informe](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/11-pruebas-de-mutacion.md) detalla también lo que sigue sin cubrir, sobre todo en la interfaz.

### Todo lo que incluye Wacom Deck

- **Perfiles por aplicación**, elegidos según la ventana activa de Hyprland, con recarga al guardar.
- **Mapa de ExpressKeys** en pantalla al apoyar el dedo en una tecla sin pulsarla.
- **Touch Ring** con cuatro modos por perfil y aviso al cambiar.
- **Menú radial** de dos a ocho acciones con una ExpressKey y el anillo.
- **Editor gráfico** con validación y copia del archivo anterior.
- **Prueba y monitor del lápiz**: presión, posición, inclinación, goma y botones.
- **Integración con Krita**: curva de presión y clics del lápiz.
- **USB y Bluetooth** en la PTH-660, con recuperación tras suspender el equipo.
- **Lectores experimentales** para PTH-860, PTH-460, PTK670 y CTL-4100, que empiezan sin emitir atajos.

### Al actualizar

- Los perfiles y ajustes de la rc.3 siguen siendo válidos.
- Si tu sesión no está en español, la interfaz pasará a inglés. Para mantener el español, elígelo en **Ajustes globales**.
- La rc.3 no admite la sección `[ui]` de `settings.toml`. Bórrala si vuelves a esa versión.

### Pendiente

- Por Bluetooth, la PTH-660 se apaga unos 17 segundos después de conectar si no se usa, y también se desconecta al mantener el centro del anillo unos tres segundos. Tras 15 minutos sin uso también se apaga, como documenta Wacom. Hubo otro corte sin explicar ([INC-023](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/INCIDENCIAS.md#inc-023)). Por USB no se ha visto.
- Las capturas de la documentación están solo en español.

Consulta la [guía de instalación](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/08-entrega.md).

---

## English

Interface and documentation in English and Spanish, five bugs fixed and many more automated tests.

> **Only used on one tablet.** The program has only been used on an Intuos Pro M (PTH-660), over USB and Bluetooth. The other models have only been checked with simulated tests and may fail.

### New since rc.3

- **English and Spanish.** The editor, the panels, the command line, the service, the installation scripts, the initial profile and all the documentation are available in both languages. They follow the session language, or you can choose one in **Global settings** in the editor.
- **Disconnection message.** When the cable is unplugged, `wacom-deck pen` and `wacom-deck monitor` show "Tablet disconnected" instead of a system error.
- **Notices in the READMEs.** They say that the program has only been used on a PTH-660 and that the project is independent of Wacom.

### Bugs fixed

- **Editor.** Changing a value deleted its comment if the comment contained quotes ([INC-026](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/INCIDENTS.md#inc-026)).
- **Pen monitor.** `wacom-deck pen` could be slow to pause or resume from the settings, and could hang on closing. Checked on the PTH-660 over USB ([INC-028](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/INCIDENTS.md#inc-028)).
- **Profiles.** A classic profile with wrong types showed an internal error. It now names the field to fix ([INC-027](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/INCIDENTS.md#inc-027)).
- **PTH-460 ring.** With a key held, lifting the finger from the ring could send shortcuts or run a radial menu action that had not been chosen. Still to be checked on a real tablet ([INC-024](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/INCIDENTS.md#inc-024)).
- **Publishing.** The script checks every checksum before uploading anything to GitHub ([INC-025](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/INCIDENTS.md#inc-025)).

### Tests

Errors were introduced into the code on purpose to see whether the tests detected them, and the eight important gaps that appeared were covered. That is how the five bugs above were found. 137 Rust tests in each language, 46 interface checks and nine scripts pass. The [report](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/11-mutation-testing.md) also describes what is still not covered, mostly in the interface.

### Everything Wacom Deck includes

- **Profiles per application**, chosen from the active Hyprland window and reloaded on save.
- **ExpressKeys map** on screen when you rest a finger on a key without pressing it.
- **Touch Ring** with four modes per profile and a notice when switching.
- **Radial menu** with two to eight actions, using an ExpressKey and the ring.
- **Graphical editor** with validation and a copy of the previous file.
- **Pen test and monitor**: pressure, position, tilt, eraser and buttons.
- **Krita integration**: pressure curve and pen clicks.
- **USB and Bluetooth** on the PTH-660, with recovery after suspending the computer.
- **Experimental readers** for the PTH-860, PTH-460, PTK670 and CTL-4100, which start without sending shortcuts.

### When updating

- Profiles and settings from rc.3 are still valid.
- If your session is not in Spanish, the interface will switch to English. To keep Spanish, choose it in **Global settings**.
- rc.3 does not accept the `[ui]` section of `settings.toml`. Remove it if you go back to that version.

### Known issues

- Over Bluetooth, the PTH-660 turns itself off about 17 seconds after connecting if it is not used, and it also disconnects when the ring center is held for about three seconds. It also turns off after 15 minutes without use, as documented by Wacom. There was another interruption without an explanation ([INC-023](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/INCIDENTS.md#inc-023)). It has not been seen over USB.
- The screenshots in the documentation are only in Spanish.

See the [installation guide](https://github.com/Stevenjsg/wacom-deck/blob/v1.0.0-rc.4/Docs/en/08-release.md).
