# Desarrollo y migración

[English](en/03-development.md)

## Fases a 28 de diciembre de 2026

| Fase | Entrega |
| --- | --- |
| 1–4 | Mapa de ExpressKeys, teclado Rust, monitor del lápiz, indicador del Touch Ring y sincronización opcional de los LED. |
| 5 | [Editor y ajustes de Krita](05-editor.md). El usuario completó varias horas de dibujo. |
| 5.1 | Recuperación tras suspender y espera de Wayland. Falta repetir [INC-016](INCIDENCIAS.md#inc-016) y [INC-017](INCIDENCIAS.md#inc-017) en una sesión real. |
| 6 | [Cinco modelos USB](06-modelos.md) y perfiles por disposición. La PTH-660 es la referencia física. |
| 7 | [Bluetooth experimental](07-bluetooth.md). Comprobado en la PTH-660. Siguen abiertos sus apagados en [INC-023](INCIDENCIAS.md#inc-023). |
| 8 | [Versión candidata y paquete de Arch](08-entrega.md). Código publicado en [GitHub](https://github.com/Stevenjsg/wacom-deck). Las versiones preliminares están en [GitHub Releases](https://github.com/Stevenjsg/wacom-deck/releases). |
| 9 | [Menú radial](09-menu-radial.md) por perfil. El usuario confirmó que funciona en la PTH-660 por Bluetooth. |
| 10 | [Publicación en AUR](10-aur.md). Receta y script preparados. Falta la cuenta del usuario. |
| 11 | Interfaz y documentación en español e inglés. |

## Hitos

| Estado | Entrega | Cómo verificarla |
| --- | --- | --- |
| Hecho | Inventario de dispositivos en Rust | `cargo run --offline -- devices` identifica el pad. Los tests excluyen lápiz y tacto. |
| Hecho | Motor de perfiles y anillo en `core` | Cargar [krita.toml](krita.toml) y reproducir eventos sintéticos sin emitir teclas. |
| Hecho | Monitor USB de solo lectura | Prueba física confirmada por el usuario. Regla instalada y verificada en [INC-004](INCIDENCIAS.md#inc-004). |
| En pruebas | Servicio e integración con Hyprland | Instalado y habilitado. Verificar [el servicio en la sesión gráfica](../README.es.md#servicio-de-usuario) al cambiar de ventana y reconectar la tableta. |
| Hecho | Panel con Quickshell | Contacto, selección de Krita y ocultación confirmados en [INC-007](INCIDENCIAS.md#inc-007). |
| Hecho | Emisión de atajos desde Rust | Activación confirmada en [INC-009](INCIDENCIAS.md#inc-009). |
| Hecho | Diagnóstico del lápiz | El usuario confirmó el panel, la presión, la goma y la posición de los botones en [INC-010](INCIDENCIAS.md#inc-010). Véase la [prueba en Krita](04-lapiz.md#prueba-en-krita). |
| Hecho | Indicador del modo del dial | El usuario confirmó la orientación y el recorrido horario en [INC-013](INCIDENCIAS.md#inc-013). Se puede reproducir con `wacom-deck preview --ring`. |
| Hecho | Ajustes y recarga automática | El usuario confirmó el funcionamiento. `wacom-deck settings krita` reflejó el ajuste local de 700 ms para las ExpressKeys. |
| Hecho | Edición de perfiles existentes y ajustes | El usuario confirmó el guardado. Se corrigió el contraste de los desplegables en [INC-014](INCIDENCIAS.md#inc-014). |
| En pruebas | Creación de perfiles y prueba de presión | Comprobar la lista de ventanas de Hyprland y la [entrada del lápiz](04-lapiz.md#prueba-de-presión-en-el-editor) en la sesión gráfica. |
| En pruebas | [Guardado reversible en Krita](04-lapiz.md#guardar-en-krita) | Comprobar la curva y las dos acciones de lienzo tras abrir Krita. Cerrar y restaurar desde el editor. |
| En pruebas | LED del dial | Se puede consultar el selector. La escritura física depende de los permisos de [INC-012](INCIDENCIAS.md#inc-012). |

## Pruebas de la fase 4

1. Ejecutar `wacom-deck preview --ring`. Comprobar la secuencia horaria del perfil de referencia. El modo 1 (Tamaño de pincel) aparece abajo a la izquierda, el 2 (Zoom) arriba a la izquierda, el 3 (Rotar lienzo) arriba a la derecha y el 4 (Capas) abajo a la derecha.
2. Tras instalar la actualización, ejecutar `systemctl --user restart wacom-deck.service wacom-deck-panel.service`. Comprobar en `wacom-deck status` que Rust emite los atajos.
3. En Krita, pulsar brevemente el centro y comprobar que el aviso coincide con el siguiente giro. Una segunda pulsación debe sustituir el aviso y reiniciar los 1,5 segundos. Girar el anillo no prolonga el aviso.
4. Mantener el centro 600 ms. Debe aparecer el mapa y conservarse el modo. Con un aviso visible, cambiar a otra ventana para comprobar que desaparece.
5. Seguir la [prueba de foco](INCIDENCIAS.md#inc-011) con un documento nuevo y una tecla mantenida. Verificar que cambiar de ventana sí libera la tecla.
6. Ejecutar `watch -n 0.5 wacom-deck led` en otra pantalla o una terminal visible y devolver el foco a Krita. Comparar el LED y el modo después de soltar el centro en pulsaciones breves y largas. Con acceso de solo lectura el controlador puede avanzar el LED en una pulsación larga. Terminar con Ctrl+C.

## Prueba de recarga sin reinicio

1. Comparar `wacom-deck settings` y `wacom-deck settings krita`. Con el perfil de referencia los valores coinciden.
2. Cambiar `expresskeys.hold_ms` en el archivo global, guardar y probar un contacto nuevo. El modo del dial debe conservarse.
3. Definir un valor distinto en el perfil y verificar que se aplica en Krita. Al eliminar el campo local se vuelve a heredar el global.
4. Si el servicio está activo, un valor inválido como `hold_ms = -1` debe dejar vigentes los últimos ajustes correctos. Corregir el archivo y comprobar la siguiente recarga antes de reiniciar.

## Casos de prueba del motor

| Secuencia | Resultado esperado |
| --- | --- |
| Giro 70 → 71 → 0 → 1 en modo pincel | Una pulsación de ] |
| Giro 1 → 0 → 71 → 70 en modo pincel | Una pulsación de [ |
| Giro 0 → 30 | Ninguna pulsación |
| Girar dos posiciones, levantar y volver a tocar | El siguiente giro empieza desde cero |
| Cuatro pulsaciones breves del centro desde el modo 1 | Modos 2, 3, 4 y 1 |
| Apoyar el dedo 999 ms y retirarlo | El mapa permanece oculto |
| Apoyar el dedo 1000 ms sin pulsar | El mapa aparece una vez sin emitir teclas |
| Pulsar y soltar una ExpressKey antes de 1 s | El atajo responde al instante y el mapa permanece oculto |
| Mantener el centro 600 ms y soltar | Mostrar y cerrar el mapa sin avanzar |
| Mantener el botón 6, pulsar y soltar el 1 | Ctrl sigue pulsado hasta soltar el 6 |
| Desconectar con una tecla pulsada | Liberar todas las teclas y ocultar el panel |

## Transición desde Python

El selector instalado por Wacom Deck está pensado para la configuración de Omarchy con el emisor `~/.local/bin/wacom-pad-krita`. La regla de `~/.config/hypr/input.lua` aplica una distribución US y desactiva los atajos del compositor para el teclado virtual de ese nombre. El nuevo teclado conserva ese identificador.

1. Con la PTH-660 conectada por USB, ejecutar `wacom-deck output rust` en la sesión gráfica. Se comprueban systemd, los perfiles, uinput, la tableta, la conexión con Hyprland y la identidad del emisor anterior.
2. El selector conserva una copia de la configuración conocida en `autostart.lua.before-wacom-deck`. Añade a la línea del emisor una condición para que Python solo arranque si falta el marcador `~/.config/wacom-deck/native`. Si encuentra una orden de Wacom desconocida, cancela la transición.
3. Tras detener el emisor anterior se espera la desaparición del teclado. Se crea el marcador y se reinicia la unidad. Si la comprobación inicial del teclado y las conexiones falla, el selector intenta recuperar el emisor anterior. Esta recuperación se aplica durante la transición.
4. Verificar `wacom-deck status` y probar en un documento temporal de Krita las ocho teclas, los cuatro modos en ambos sentidos y la presión del lápiz. Comprobar que cada acción se ejecuta una vez y que una pulsación larga muestra el mapa sin cambiar de modo. Salir de Krita manteniendo Ctrl para comprobar que se libera.
5. Para volver, ejecutar `wacom-deck output python`. Se para el teclado Rust, se elimina el marcador y se recupera el script original. El servicio vuelve a trabajar en modo de observación. La condición de arranque sigue permitiendo Python en las sesiones siguientes.

La prueba `bash tests/switch-output.sh` usa dispositivos, procesos y servicios simulados en una carpeta temporal. Los tests de teclado construyen la definición de libevdev y comprueban las secuencias de eventos sin enviarlas al escritorio.

## Comprobación en Krita y recuperación

Con el lienzo de prueba abierto, deja `wacom-deck watch` en una terminal y vuelve a enfocar Krita. El estado «Sin perfil» es normal mientras la terminal tiene el foco.

| Prueba | Resultado esperado |
| --- | --- |
| Apoyar el dedo 1 s en el botón 3 sin apretar y después pulsarlo una vez | Primero se muestra el mapa. El borrador cambia de estado una sola vez al pulsar. |
| Girar en modo 1 y pasar al 2 con una pulsación corta | Primero varía el tamaño del pincel. En el modo 2 cambia el zoom. El mapa indica Zoom 2/4. |
| Mantener el centro 600 ms en modo 2 | El mapa se abre y se cierra sin avanzar al modo 3. |
| Avanzar al modo 3 y luego al 4 | El anillo gira el lienzo y después cambia de capa. Usar un documento con al menos dos capas. |
| Mantener el botón 6 al salir de Krita | Ctrl queda liberado en la ventana de destino. |
| Volver a conectar la tableta y dibujar con distintos niveles de presión | Los atajos vuelven a responder y el lápiz conserva la sensibilidad configurada en Krita. |

Si falla una prueba, vuelve con `wacom-deck output python`. Comprueba en `wacom-deck status` que Rust indica «Solo lectura» y verifica en Krita que el script original responde. El estado de solo lectura por sí mismo no confirma que Python esté activo.

Para investigar un fallo consulta `journalctl --user -u wacom-deck.service -b -n 50`. Si el selector intentó relanzar Python, su salida se guarda en `$XDG_RUNTIME_DIR/wacom-pad-krita.log`. Registra el resultado en [INC-009](INCIDENCIAS.md#inc-009).
