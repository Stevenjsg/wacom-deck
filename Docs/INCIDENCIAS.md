# Incidencias de Wacom Deck

Registrar cada problema con un identificador consecutivo, la fecha local de Madrid en formato AAAA-MM-DD y un título. Incluir el estado, el síntoma, el impacto y la forma de comprobar la solución. Añadir las novedades con fecha a la misma entrada y conservar el historial al cerrarla. Enlazar los cambios desde el [historial](CHANGELOG.md).

<a id="inc-019"></a>
## 2026-12-27 — INC-019 · Publicación en GitHub sin conexión

**2026-12-27.** Al principio el repositorio no existía y el cliente gh no podía conectar con api.github.com. Después se verificó la existencia del repositorio público, se configuró el remoto y se incorporó el archivo de exclusiones del commit inicial. La primera escritura devolvió 403 porque el conector solo tenía acceso a una selección de repositorios. El paquete local funciona de forma independiente. Queda verificar el contenido publicado y la entrega preliminar.

**2026-12-27 — Código publicado.** Tras conceder acceso al conector se publicaron las fases en [main](https://github.com/Stevenjsg/wacom-deck) con el commit inicial intacto. Los 85 archivos de [a772302](https://github.com/Stevenjsg/wacom-deck/commit/a772302efb6eb088428bcf710808d2159c29382a) coinciden con la candidata. El acceso de escritura del conector está resuelto. Queda la [entrega preliminar](08-entrega.md#publicar-la-candidata) porque el conector carece de operaciones para etiquetas y Releases y la terminal no resuelve los dominios de GitHub.

<a id="inc-018"></a>
## 2026-12-27 — INC-018 · La terminal muestra los modos originales al reasignar un dial

**Corregida.** La orden `show` recorría todos los modos del perfil y omitía las asignaciones particulares. Ahora consulta el mismo modo asignado que el motor para cada posición de cada dial. La prueba `tests/models.sh` verifica que la primera posición del segundo dial llama a la cuarta acción del perfil. También se evita presentar valores nulos en `watch` cuando el modelo carece de anillo.

<a id="inc-017"></a>
## 2026-12-23 — INC-017 · El panel arranca antes de que Wayland esté disponible

**Estado** — Reproducida en los registros de inicio de sesión.

**2026-12-27 — Fase 5.1.** El lanzador espera al socket indicado por WAYLAND_DISPLAY y vuelve a consultar el entorno de systemd durante el arranque. Pendiente de verificar en el próximo inicio de sesión.

Los días 22 y 23 de diciembre, en cuatro arranques, Quickshell indicó `Failed to create wl_display` al iniciar `wacom-deck-panel.service`. El primer proceso terminó y systemd volvió a lanzarlo tras cinco segundos. Después apareció `Configuration Loaded`. El panel tarda más en estar disponible y deja informes de fallo. Estas entradas se produjeron al arrancar la sesión y no demuestran la causa de [INC-016](#inc-016).

**Comprobación** — Revisar `journalctl --user -b -u wacom-deck-panel.service`. Probar que el panel espere a que la sesión tenga un socket Wayland válido y que cargue a la primera sin fijar el nombre de la pantalla ni añadir una espera incondicional.

<a id="inc-016"></a>
## 2026-12-23 — INC-016 · Las vistas previas fallan en Krita tras volver de la suspensión

**Estado** — Comunicada por el usuario tras varias horas de dibujo. Pendiente de reproducción.

**2026-12-27 — Fase 5.1.** Se añadió una medida de recuperación sin atribuir el fallo a una causa confirmada. Los lectores del servicio comparan los relojes de arranque y actividad. Tras una suspensión superior a medio segundo se renuevan los descriptores, se sueltan las teclas y se vuelve a consultar el foco. El panel recrea la superficie cuando vuelve a recibir un estado válido. Se probaron un salto de reloj y la recuperación del mapa con el mismo perfil. Queda la prueba de suspensión física.

El usuario observó el fallo el 22 de diciembre y recuperó las vistas previas al cerrar y volver a abrir Krita. Falta distinguir si falló la detección de contacto, la selección de perfil o la presentación en pantalla. El diario consultado del día 22 no muestra una transición de suspensión y reanudación que se pueda relacionar con el síntoma. El entorno de desarrollo tampoco puede consultar el socket de la sesión por [INC-005](#inc-005).

**Hipótesis** — El servicio consulta la ventana activa al conectarse a Hyprland y luego sigue eventos. Si se pierde un cambio de foco mientras la conexión permanece abierta, puede quedarse con otra clase. El panel también puede perder la superficie al cambiar la pantalla. Reabrir Krita implica un cambio de foco y no permite identificar por sí solo el origen.

**Prueba de reproducción** — Iniciar la observación antes de suspender para consultar lo ocurrido sin cambiar el foco de Krita durante el fallo. La salida se limita al estado del pad y el perfil, sin títulos ni trazos.

```bash
wacom-deck watch --json | jq --unbuffered -c '{
  hora: (now | todateiso8601), connected, hyprland, focus_id, profile,
  contactos: [.buttons[] | select(.touched) | .number], map_visible, mode
}'
```

Con Krita enfocada, apoyar un dedo más de un segundo, retirarlo y cambiar de modo. Repetir después de reanudar y desbloquear. Verificar por separado si siguen funcionando los atajos. La hora de la consulta se muestra en UTC.

| Estado observado durante la prueba | Qué revisar |
| --- | --- |
| `connected` es falso | Comprobar la conexión, el lector USB y los permisos. El lector de informes actual no acepta Bluetooth. |
| `hyprland` es falso o falta el perfil con Krita enfocada | Revisar la reconexión y la clase de ventana activa. |
| El perfil es correcto y faltan contactos | Revisar la lectura de informes del pad. |
| Hay contacto continuo pero `map_visible` sigue en falso | Revisar el plazo de contacto configurado y si se interrumpe por cambios de foco. |
| `map_visible` pasa a verdadero y no aparece el mapa | Revisar el socket del panel y la pantalla de destino de Quickshell. |

**Recuperación sin cerrar el dibujo** — Probar a cambiar de ventana y volver a Krita. Si el servicio está enviando el mapa y sigue sin verse, probar `systemctl --user restart wacom-deck-panel.service`. Este comando reinicia únicamente el panel. Si se reprodujo el fallo, anotar también si se apagó solo la pantalla o se suspendió el equipo, y el tipo de conexión de la tableta.

<a id="inc-015"></a>
## 2026-12-21 — INC-015 · El selector podía mantener el perfil anterior tras crear otro

**Estado** — Corregida el 2026-12-21 durante las pruebas de la fase 5.

Al crear un perfil cuyo índice quedaba fuera de la lista anterior, el selector seguía mostrando la aplicación de origen. Se cargaba el índice antes de actualizar la lista. El editor ahora carga primero la lista y selecciona por archivo. También se sustituyó el uso de `flatMap`, que impedía obtener las clases de ventana en el entorno QML instalado.

**Comprobación** — `test_newProfile` comprueba el filtrado de clases y que se muestran el nombre y el archivo correctos. Quickshell creó y seleccionó Inkscape con una lista de ventanas simulada y perfiles temporales.

<a id="inc-014"></a>
## 2026-12-21 — INC-014 · Texto ilegible en los desplegables del editor con tema claro

**Estado** — Corregida el 2026-12-21. Verificada fuera de pantalla con Lupine y Matte Black.

El usuario confirmó que los cambios se guardan y mostró una captura con «Krita» en blanco sobre fondo claro. La opción resaltada de Qt Basic combinaba el texto previsto para el color de acento con un fondo claro. Los selectores de aplicación y monitor del lápiz ahora usan el texto del tema sobre un fondo con un matiz del color de acento.

**Comprobación** — Cambiar de tema con el desplegable abierto y comprobar las filas normales y resaltadas. La prueba `test_openMenusFollowTheme` cubre los selectores de aplicación, perfil y ajustes globales.

<a id="inc-013"></a>
## 2026-12-21 — INC-013 · El aviso del Touch Ring comenzaba en el cuadrante opuesto

**Estado** — Cerrada el 2026-12-21 tras la confirmación del usuario.

El aviso situaba el modo 1 arriba a la derecha. El usuario confirmó que en la PTH-660 empieza abajo a la izquierda y avanza en sentido horario. Se giraron las marcas del indicador 180° sin cambiar la numeración, los atajos ni el selector físico.

**Comprobación** — Se revisaron las cuatro capturas de la vista previa y se añadió una prueba QML que verifica las coordenadas de las marcas activas en cada modo. El archivo instalado está actualizado. El reinicio del panel desde el entorno de desarrollo sigue limitado por [INC-005](#inc-005).

**2026-12-21 — Validación.** El usuario confirmó que la orientación corregida del aviso coincide con la disposición de los LED de la tableta.

<a id="inc-012"></a>
## 2026-12-21 — INC-012 · Selector del LED de la PTH-660 en modo de solo lectura

**Estado** — Pendiente de comprobación en la sesión gráfica.

El sistema expone los cuatro LED. `wacom-deck led` detectó el LED 1 de 4 y acceso de solo lectura a `wacom_led/status_led0_select` en el entorno de desarrollo. Los valores de brillo fueron 255, 0, 0 y 0. No se modificaron los permisos. El servicio puede corregir el LED al soltar el centro si tiene acceso de escritura. Sin él, una consulta larga puede dejar el LED en un modo distinto al del panel.

**Comprobación** — Seguir las [pruebas de la fase 4](03-desarrollo.md#pruebas-de-la-fase-4) y registrar si el LED se corresponde con el aviso y con el siguiente giro. La prueba automatizada usa un selector simulado.

<a id="inc-011"></a>
## 2026-12-20 — INC-011 · Un cambio de título de la ventana activa reinicia el motor

**Estado** — Corregida en el código el 2026-12-21. Pendiente de verificación en la sesión gráfica.

`hypr::events` envía `Message::Focus` con cada línea `activewindow>>`, y `Engine::focus` llama siempre a `reset`, aunque la clase no cambie. Hyprland también emite `activewindow` cuando cambia el título de la ventana que tiene el foco. Krita cambia el título al modificar un documento sin guardar o al pasar de un documento a otro. No se pudo observar el flujo de eventos desde el entorno de desarrollo.

**Impacto** — En modo «teclado Rust», un cambio de título mientras se mantiene una ExpressKey suelta sus teclas. Por ejemplo, Ctrl o Shift se sueltan al dar el primer trazo en un documento nuevo. También oculta el mapa, cancela la pulsación larga del centro y descarta el giro acumulado del anillo.

**Propuesta** — Leer `activewindowv2>>DIRECCIÓN` y reiniciar solo si cambia la dirección de la ventana o la clase. Así se mantiene el reinicio previsto al pasar a un diálogo de la misma clase. Añadir una prueba con un evento de título repetido sin cambio de dirección.

**2026-12-21 — Corrección.** Se combinan clase y dirección para distinguir una actualización del título de un cambio de ventana. Una prueba de regresión conserva Ctrl y un giro parcial durante un cambio de título simulado y libera Ctrl una sola vez al pasar a un diálogo de Krita.

**Comprobación** — Con el teclado Rust activo, abrir un documento nuevo en Krita, mantener el botón 6 (Ctrl) y dar un trazo. Comprobar que Ctrl sigue activo al cambiar el título. Pasar a otra ventana para verificar que Ctrl se libera. La máscara de botones de `watch` solo indica la pulsación física.

<a id="inc-010"></a>
## 2026-12-20 — INC-010 · Validación física del monitor del lápiz

**Estado** — Cerrada el 2026-12-21 tras la prueba física del usuario.

El entorno de desarrollo permite consultar el descriptor USB en sysfs, pero al abrir `/dev/hidraw0` devuelve «No such file or directory». Tampoco ofrece acceso al compositor. Se verificaron la decodificación con informes sintéticos y el panel con datos simulados fuera de pantalla. Falta confirmar la lectura en directo, la correspondencia física de los botones y el comportamiento sobre el lienzo.

**2026-12-20 — Primera prueba en terminal.** El usuario indica que `wacom-deck pen` parece funcionar bien. Queda por comprobar el panel sobre el lienzo, la respuesta de la presión y la goma y qué código corresponde a cada botón lateral.

**2026-12-21 — Panel y botones laterales.** El usuario confirmó que el panel se ve correctamente y que los indicadores responden al pulsar los botones del lápiz. La captura muestra el panel en reposo con «Acerca el lápiz» y un 0 % de presión.

**2026-12-21 — Validación final.** El usuario confirmó que la barra sube al aumentar la presión, que aparece «Goma» al invertir el lápiz y que el botón 1 es el más cercano a la punta. El botón 2 es el más alejado. La [prueba en Krita](04-lapiz.md#prueba-en-krita) recoge esta correspondencia para futuras comprobaciones.

<a id="inc-009"></a>
## 2026-12-20 — INC-009 · Activación del teclado nativo en la sesión gráfica

**Estado** — Cerrada el 2026-12-20. El usuario confirmó el funcionamiento. El diario de wacom-deckd registró el arranque en modo «teclado Rust» a las 20:58:56 y el marcador native está presente.

La ejecución de `wacom-deck output rust` se detuvo al intentar recargar systemd por la restricción del bus de usuario descrita en [INC-005](#inc-005). El entorno de desarrollo tampoco expone /dev/uinput ni los nodos hidraw. Se comprobó que seguía presente el teclado de Python y que no se creó el marcador de salida nativa.

**Pruebas de regresión** — Tras actualizar el servicio, comprobar los atajos, el dial y la respuesta del lápiz según la [guía de transición](03-desarrollo.md#transición-desde-python). La simulación cubre el cambio, el regreso a Python y la recuperación ante fallo de arranque.

<a id="inc-008"></a>
## 2026-12-20 — INC-008 · Aviso de Qt al registrar el identificador de aplicación

**Estado** — En observación. Sin impacto visible en la vista previa ni en el panel del lápiz.

**2026-12-21 — Panel del lápiz.** El registro de `pen.qml` muestra el mismo aviso después de `Configuration Loaded`. El usuario confirmó que el panel se muestra y detecta los botones laterales.

Los registros de Quickshell de las 20:22 y las 20:23 muestran que tanto `preview.qml` como `shell.qml` cargaron su configuración. Después, Qt recibió el aviso `Connection already associated with an application ID` al intentar registrar la conexión con el portal. El usuario confirmó que la vista previa se ve correctamente. El diario de systemd confirma el arranque de ambas unidades.

El [debate sobre el registro en xdg-desktop-portal](https://github.com/flatpak/xdg-desktop-portal/issues/1612) recoge el mismo aviso. El mensaje por sí solo no identifica qué componente registró primero la conexión. Se mantienen los diagnósticos de Qt. Si el panel deja de aparecer, comprobar el estado de las dos unidades y los errores posteriores a la carga.

<a id="inc-007"></a>
## 2026-12-20 — INC-007 · La capa de Wayland requiere verificación en el escritorio

**Estado** — Cerrada el 2026-12-20. El usuario confirmó en su sesión que el mapa aparece solo en Krita al tocar una ExpressKey física y desaparece al retirar el dedo.

Qt pudo renderizar el mapa de contacto y pulsación fuera de pantalla. Quickshell requiere el backend de Wayland para crear PanelWindow, que qmllint marca como no instanciable en sus metadatos estáticos. El entorno de desarrollo tampoco permite arrancar la unidad en el bus de usuario, según [INC-005](#inc-005).

**Comprobaciones adicionales** — Quedan como pruebas de regresión el cambio de monitor y el uso del lápiz durante la superposición.

<a id="inc-006"></a>
## 2026-12-20 — INC-006 · Líneas consecutivas repetidas en watch

**Estado** — Cerrada el 2026-12-20. El usuario confirmó la corrección en su sesión tras las pruebas con un flujo simulado.

La vista de texto representaba igual el contacto y la pulsación de una ExpressKey. Tampoco mostraba el cambio del campo center. Se reprodujo el síntoma con estados JSON distintos que producían la misma línea.

**Solución** — Comparar el texto con la última línea mostrada. La prueba cubre contacto, pulsación, liberación, cambio del botón central y regreso a un estado anterior. La salida JSON mantiene todos los cambios. La comprobación de la sesión física desde el entorno de desarrollo sigue limitada por [INC-005](#inc-005).

<a id="inc-005"></a>
## 2026-12-20 — INC-005 · El entorno de desarrollo bloquea los sockets Unix

**Estado** — El usuario confirmó la recepción de mensajes de watch en su sesión el 2026-12-20. La restricción del entorno de desarrollo persiste. Quedan por verificar la reconexión USB y el cambio de foco.

El entorno devuelve EPERM al crear o conectar sockets Unix, incluido el bus de usuario. La verificación con systemd-analyze tampoco pudo completarse. Se comprobó el enlace de arranque con `systemctl --user --root=/ is-enabled wacom-deck.service`, que respondió `enabled`. Esto no verifica que el proceso esté activo.

**2026-12-21 — Activación de la fase 4.** Los binarios y los archivos QML están instalados. El bus de usuario rechazó el reinicio de las dos unidades desde el entorno de desarrollo. Para activar la actualización, ejecutar `systemctl --user restart wacom-deck.service wacom-deck-panel.service` en la sesión gráfica.

**2026-12-21 — Espera de las ExpressKeys.** Se instalaron los binarios actualizados. El bus de usuario rechazó el reinicio desde el entorno de desarrollo. Para activar la espera de un segundo basta con ejecutar `systemctl --user restart wacom-deck.service` en la sesión gráfica.

**2026-12-21 — Activación de la recarga automática.** El bus de usuario rechazó el reinicio tras instalar los cambios de Rust y QML. Para cargar esta versión, ejecutar una vez `systemctl --user restart wacom-deck.service wacom-deck-panel.service` desde la sesión gráfica. Los cambios posteriores de ajustes y perfiles se recargan al guardar. El observador se comprobó con archivos temporales.

**2026-12-21 — Confirmación de los ajustes.** El usuario confirmó el funcionamiento tras la actualización. La consulta del perfil de Krita refleja los 700 ms elegidos en la configuración global. La restricción del bus sigue limitada al entorno de desarrollo.

**Cierre previsto** — Arrancar la unidad en la sesión gráfica, ejecutar [watch](../README.md#servicio-de-usuario) y verificar el cambio a Krita, el regreso a la terminal, los contactos del pad y la reconexión USB. Comprobar la salida de `status --json`.

<a id="inc-004"></a>
## 2026-12-20 — INC-004 · El monitor USB requirió sudo

**Estado** — Cerrada el 2026-12-20.

El usuario confirmó que el monitor funciona al elevar privilegios. La regla de Krita cubre los eventos del pad y uinput. El nodo hidraw de la interfaz 00 carecía de la etiqueta uaccess.

Se añadió [70-wacom-deck.rules](../packaging/udev/70-wacom-deck.rules). La validación con udevadm verify fue satisfactoria. En udevadm test se aplicó a hidraw0 y se excluyeron hidraw1 e hidraw2. Los números de nodo pueden variar tras reconectar.

**2026-12-20 — Verificación del acceso de usuario.** El usuario confirma el funcionamiento tras el ajuste de permisos. La regla instalada coincide con la del repositorio. La interfaz 00 tiene la etiqueta uaccess y la 02 queda excluida.

<a id="inc-003"></a>
## 2026-12-20 — INC-003 · El entorno de desarrollo no expone el nodo hidraw

**Estado** — Prueba física confirmada por el usuario el 2026-12-20 con sudo. El aislamiento del entorno de desarrollo persiste. El acceso de usuario se sigue en [INC-004](#inc-004).

El descriptor del pad USB 056a:0357 se pudo leer en sysfs. El monitor seleccionó hidraw0, pero abrir `/dev/hidraw0` devolvió ENOENT. En este entorno tampoco está visible `/dev/input/event6`. No se modificaron los permisos ni las reglas de dispositivos.

**Impacto** — Los informes simulados cubren el contacto y el giro. Quedan por verificar los eventos reales, el orden físico de las teclas y el sentido de giro.

**Cierre previsto** — Ejecutar la [prueba del monitor](../README.md#probar-los-sensores-y-el-touch-ring) en la sesión con acceso al dispositivo y registrar el resultado.

<a id="inc-001"></a>
## 2026-12-20 — INC-001 · Cargo no pudo acceder a crates.io

**Estado** — Abierta con solución provisional.

Al ejecutar `cargo search toml --limit 1`, Cargo no pudo resolver `index.crates.io`. El entorno tampoco disponía de copias locales de Serde y toml.

**Impacto** — La carga y recarga de perfiles requiere Python 3.11 o posterior. El adaptador `crates/core/src/decode.py` usa tomllib para leer los archivos. El procesamiento de eventos permanece en Rust.

**Cierre previsto** — Cuando Cargo disponga de las dependencias, sustituir el adaptador por Serde y toml. Comprobar la carga y el rechazo de perfiles inválidos, ejecutar las pruebas y verificar que la CLI admite los perfiles sin Python.

<a id="inc-002"></a>
## 2026-12-20 — INC-002 · La consulta de dispositivos de Hyprland no devolvió JSON válido

**Estado** — Pendiente de verificación.

Durante el diagnóstico inicial, el lector de JSON falló al procesar la salida de `hyprctl -j devices`. La causa no se confirmó.

**Impacto** — Se identificó el pad mediante `/proc/bus/input/devices`. El comando `wacom-deck devices` funciona con esa fuente. El fallo observado no permite deducir si funciona la detección de la ventana activa.

**Cierre previsto** — Repetir la consulta dentro de una sesión de Hyprland, revisar la salida de error y el código de retorno y comprobar que la respuesta contiene JSON válido.

**2026-12-20 — Comprobación del foco.** Desde el entorno de desarrollo, `hyprctl activewindow -j` devolvió `Couldn't set socket timeout (2)`. Queda pendiente comprobar la consulta en la sesión gráfica y probar el manejo de una pérdida de conexión.

**2026-12-20 — Integración por IPC.** El servicio escucha los eventos de foco y consulta la ventana inicial directamente por socket. Pasaron las pruebas con eventos fragmentados, título con comas, ventana vacía y desconexión. La comprobación de la sesión real depende de [INC-005](#inc-005).
