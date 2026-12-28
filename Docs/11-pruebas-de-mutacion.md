# Informe de pruebas de mutación

[English](en/11-mutation-testing.md)

Hecho el 28 de diciembre de 2026. Se introducen errores pequeños en el código, de uno en uno, y se ejecutan las pruebas. Si alguna falla, el error se ha detectado. Si todas pasan, el mutante sobrevive y señala algo que las pruebas no comprueban.

## Resultado

| Capa | Mutantes válidos | Detectados | Supervivientes | Detección |
| --- | --- | --- | --- | --- |
| Rust | 1079 | 766 | 313 | 71 % |
| Python | 199 | 167 | 32 | 84 % |
| Scripts | 244 | 146 | 98 | 60 % |
| QML | 946 | 352 | 594 | 37 % |
| Total | 2468 | 1431 | 1037 | 58 % |

Otros 78 mutantes de Rust no compilan y no cuentan. Los que bloquean las pruebas hasta agotar el tiempo cuentan como detectados: 5 en Rust y 3 en QML.

Las pruebas detectan bien los errores en el motor, los perfiles y el guardado. Son débiles en todo lo que habla con la tableta, con Hyprland o con el servicio en marcha.

## Rust por archivo

| Parte | Detección | Archivos |
| --- | --- | --- |
| Bien cubierto | 84–100 % | `lang` 27/27, `hid` 64/65, `state` 46/47, `profiles` 72/75, `krita` 95/102, `engine` 164/182, `pen` (núcleo) 62/69, `config` 7/8, `editor` 42/50 |
| Parcial | 50–77 % | `lib` 7/9, `activity` 10/13, `resume` 12/16, `led` 7/10, `hypr` 9/14, `main` (CLI) 55/98, `model` 30/57, `keyboard` 8/16 |
| Débil | 0–42 % | `input` 24/56, `pen_control` 7/17, `usb` 7/21, `client` 3/17, `main` (servicio) 2/24, `pen` (CLI) 6/68, `monitor` 0/18 |

## Huecos importantes

Esta lista y las tablas describen el estado al hacer el informe. Los ocho huecos se trataron [después](#seguimiento).

1. **Permiso para tabletas sin verificar.** `Device::allowed` puede devolver siempre «sí» sin que falle ninguna prueba. Es la protección que impide emitir teclas en un modelo o una conexión sin habilitar.
2. **Lectura evdev.** Las teclas, el centro y los diales que llegan por `input.rs` apenas se comprueban. Los modelos que no usan los informes directos dependen de esa lectura.
3. **Servicio en marcha.** No hay pruebas del bucle principal, del envío de teclas, del LED ni de que se suelten las teclas al reiniciar la entrada (`State::reset_input`).
4. **Clientes de la CLI.** `watch`, `monitor` y el monitor del lápiz solo se prueban a mano.
5. **Publicación.** En `publish.sh` y `aur.sh` se puede borrar la comprobación del correo privado sin que falle ninguna prueba. En `publish.sh` ocurre lo mismo con la del repositorio, la de visibilidad y las de sumas.
6. **Cambio de emisor.** En `switch-output.sh` no se fuerzan casi ninguno de los errores previos, como un cambio ya en curso o varios emisores activos.
7. **Validación de perfiles.** Faltan casos con campos desconocidos en algunas secciones, tipos incorrectos y un menú de nueve acciones.
8. **Archivos con finales de línea de Windows** o sin salto final. El editor los contempla, pero ninguna prueba los usa.

## QML

Unos 340 de los 594 supervivientes son de aspecto: posiciones, márgenes, colores y trazos. Se revisan con capturas. El resto, unos 260, incluye lógica. La división se hizo con una regla automática y es aproximada.

`Feed.qml` detecta 85 de 110. Faltan casos del editor: botones desactivados mientras se guarda, cambio de modelo con una página que no existe y limpieza de los mensajes. La prueba de presión solo detecta 32 de 140, aunque buena parte es dibujo.

## Defecto en las pruebas

`tests/i18n.sh` fallaba al azar con el equipo cargado. `grep -q` cerraba la tubería antes de que `wacom-deck` terminara de escribir. Se corrigió, y después también en `tests/models.sh` y `tests/editor.sh`.

El defecto contaba como detecciones lo que eran fallos casuales. Se repitieron las 135 dudosas de Rust, de las que 124 sobrevivían, y toda la tanda de Python. Con los scripts corregidos, la suite sin mutar pasó 240 ejecuciones de control bajo carga sin ningún fallo.

## Límites

- Algunos supervivientes son equivalentes, es decir, no cambian el comportamiento. En `engine.rs` hay al menos cuatro. No se revisaron uno a uno, así que la detección real es algo mayor.
- Rust se mutó con `cargo-mutants` 27.1.0 y los demás con un mutador propio más sencillo. Los porcentajes de las capas no son comparables con exactitud.
- No se mutaron `install-user.sh`, `release.sh`, `shell.qml`, `Overlay.qml`, `preview.qml`, `pen.qml` ni `editor.qml`. No tienen una prueba automática propia.
- Todo se ejecutó en copias aisladas, sin red ni acceso a la tableta.
- Al hacer el informe no se añadieron pruebas para los supervivientes.

## Seguimiento

El mismo día se añadieron pruebas para los ocho huecos y se repitieron sus mutantes.

| Archivo | Antes | Después |
| --- | --- | --- |
| `input` | 24/56 | 61/62 |
| `main` (servicio) | 2/24 | 21/24 |
| `hypr` | 9/14 | 13/14 |
| `led` | 7/10 | 10/11 |
| `keyboard` | 8/16 | 10/16 |
| `publish.sh` | 39/56 | 52/56 |
| `aur.sh` | 30/45 | 44/45 |
| `client` | 3/17 | 16/17 |
| `monitor` | 0/18 | 17/19 |
| `pen` (CLI) | 6/68 | 65/69 |
| `pen_control` | 7/17 | 12/17 |
| `main` (CLI) | 55/98 | 98/98 |
| `switch-output.sh` | 68/125 | 116/125 |
| `start-panel.sh` | 9/18 | 17/18 |
| `decode.py` | 99/118 | 116/116 |
| `editor.py` | 68/81 | 78/81 |
| `profiles` | 72/75 | 75/75 |
| `editor` | 42/50 | 49/50 |
| `krita` | 95/102 | 102/102 |

- **Permiso.** Se detectan todos los cambios en `Device::allowed`, y también los de la selección manual del modelo. Una prueba recorre los modelos con y sin permiso, y otra comprueba que el servicio no emite nada sin él.
- **Lectura evdev.** Se comprueban las teclas, el centro, los diales y el anillo de los tres modelos con las secuencias del controlador de Linux. Así apareció [INC-024](INCIDENCIAS.md#inc-024), ya corregida.
- **Servicio.** El bucle principal se prueba con un registro en lugar del teclado. Cubre que las teclas se suelten al perder el foco, desconectar o recargar. El ejecutable real se prueba en modo de lectura con un Hyprland simulado.
- **Clientes de la CLI.** El ejecutable real se prueba con un servicio simulado: espera al arranque, lectura única, seguimiento, silencio y cierre. `monitor` y `pen` reciben informes simulados en lugar de la tableta. Así apareció [INC-028](INCIDENCIAS.md#inc-028), ya corregida. Los supervivientes son equivalentes, dependen de una terminal o tratan errores del kernel que no se pueden provocar.
- **Publicación.** Se fuerza cada rechazo a partir de una entrega correcta y se comprueba que GitHub y AUR simulados no cambian: correo personal, otra cuenta, repositorio privado, sumas, novedades y versión. Así apareció [INC-025](INCIDENCIAS.md#inc-025), ya corregida. Los cuatro supervivientes de `publish.sh` son comprobaciones que otra línea también cubre.
- **Cambio de emisor.** Cada requisito se incumple por separado en una sesión simulada que sí podría cambiar, y se comprueba que no se detiene Python ni se modifica el arranque. También se prueba la recuperación si el servicio falla, el cambio se interrumpe o el teclado no desaparece. De los nueve supervivientes, dos son pausas y los demás repiten lo que otra línea ya cubre o necesitan otro usuario del sistema.
- **Validación de perfiles.** Se comprueba el mensaje exacto de cada campo desconocido o de tipo incorrecto, y los límites de modos, sectores y asignaciones a ambos lados del valor. Así apareció [INC-027](INCIDENCIAS.md#inc-027), ya corregida.
- **Finales de línea.** El editor se prueba con archivos de Windows, sin salto final y con `#` dentro de un nombre, y se compara el archivo completo. Así apareció [INC-026](INCIDENCIAS.md#inc-026), ya corregida. Los tres supervivientes de `editor.py` no cambian el comportamiento.
- **Sin cubrir.** Crear el teclado de uinput, escribir en él y leer una tableta real necesitan el dispositivo. Se comprueban a mano.
