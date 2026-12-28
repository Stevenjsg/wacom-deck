# Incidencias de Wacom Deck

[English](en/INCIDENTS.md)

Registrar cada problema con un identificador consecutivo, la fecha local de Madrid en formato AAAA-MM-DD y un título. Incluir el estado, el síntoma, el impacto y la forma de comprobar la solución. Añadir las novedades con fecha a la misma entrada y conservar el historial al cerrarla. Enlazar los cambios desde el [historial](CHANGELOG.md). Escribir la entrada en los dos idiomas.

<a id="inc-028"></a>
## 2026-12-28 — INC-028 · El monitor del lápiz recibía tarde los cambios y podía no cerrarse

**Cerrada.** Se encontró al probar `wacom-deck pen` con un servicio simulado. Nadie la ha comunicado.

El monitor pasa el estado del servicio a `jq` por una tubería. La copia usaba `splice`, una operación del kernel que bloquea la tubería mientras espera el siguiente mensaje. `jq` no podía leer el que ya había llegado, y tampoco terminaba al detenerlo.

**Impacto.** Al abrirlo, pausarlo o reanudarlo desde los ajustes, el monitor podía esperar a que el servicio enviara otro estado, por ejemplo al tocar una tecla. Al cerrarse por un error, podía quedarse colgado. Depende del momento en que llegue cada mensaje. Los atajos y el dibujo no se ven afectados.

**Solución.** El estado se copia con lecturas y escrituras normales.

**Comprobación.** `cargo test -p wacom-deck pen` se bloqueaba antes del cambio y ahora termina. Con la tableta, abrir `wacom-deck pen` sin tocar las teclas y desactivar y activar el lápiz en los ajustes. El aviso debe salir enseguida.

**2026-12-28 — Cerrada.** El usuario confirmó que funciona en la PTH-660 por USB con la versión instalada. En su captura, el monitor pasa a «Monitor en pausa» y vuelve a «Monitor activo» al cambiar el ajuste. Al desconectar el cable termina con `Input/output error (os error 5)` y devuelve la terminal.

<a id="inc-027"></a>
## 2026-12-28 — INC-027 · Un perfil clásico con tipos incorrectos mostraba un error interno

**Cerrada.** Se encontró al ampliar las pruebas de validación. Nadie la ha comunicado.

En un perfil sin `format`, escribir `buttons` o `ring` con algo que no es una tabla, como `ring = 3`, producía una traza de Python en lugar del aviso habitual. El perfil se rechazaba igualmente y el servicio conservaba el anterior.

**Solución.** Los tipos se comprueban antes de contar los controles. El mensaje indica el campo y lo que se espera.

**Comprobación.** `cargo test -p wacom-deck-core --test profiles` revisa el mensaje exacto de cada tipo incorrecto.

<a id="inc-026"></a>
## 2026-12-28 — INC-026 · El editor podía perder un comentario que contiene comillas

**Cerrada.** Se encontró al ampliar las pruebas del editor. Nadie la ha comunicado.

Al cambiar un valor cuyo comentario contiene comillas, como `name = "Cortar"  # nota "propia"`, el editor borraba el comentario entero. El valor se guardaba bien y la copia previa conserva el texto.

**Solución.** El comentario empieza en el primer `#` que deja delante TOML válido. Los `#` que forman parte de un nombre se siguen respetando.

**Comprobación.** `bash tests/editor.sh` compara el archivo completo tras editar una línea, también con finales de línea de Windows y sin salto final.

<a id="inc-025"></a>
## 2026-12-28 — INC-025 · Una suma pública incorrecta se detectaba después de subir la etiqueta

**Cerrada.** Se encontró al ampliar las pruebas de publicación. No llegó a ocurrir en ninguna entrega.

`packaging/publish.sh` comprobaba `SHA256SUMS.public` después de enviar `main` y la etiqueta a GitHub. Si el archivo faltaba o estaba anticuado, quedaba una etiqueta pública sin entrega. Al repetir, el script respondía que la versión ya estaba publicada.

**Solución.** Todas las sumas se comprueban antes de subir nada.

**Comprobación.** `bash tests/publish.sh` altera y borra ese archivo, y verifica que GitHub simulado no cambia.

<a id="inc-024"></a>
## 2026-12-28 — INC-024 · En la PTH-460 una tecla pulsada simulaba un contacto en el anillo

**Corregida, sin comprobar en la tableta.** Se encontró al escribir pruebas de la lectura evdev y revisar `wacom_wac.c` de Linux 7.3. Nadie la ha comunicado. No afecta a la PTH-660 ni a la PTH-860, que usan informes directos.

Al levantar el dedo del anillo, el kernel envía la posición 0. La única señal de que no hay contacto es `ABS_MISC`, que sigue activa mientras haya una tecla pulsada. El lector tomaba ese 0 por un dedo en el extremo izquierdo.

**Impacto.** Con una tecla mantenida, apoyar o levantar el dedo cerca de ese extremo emitía atajos de giro. Abrir el menú radial y soltar la tecla sin tocar el anillo ejecutaba la acción de la izquierda. La salida de este modelo está desactivada de fábrica.

**Solución.** Con una tecla o el centro pulsados, la posición 0 no cuenta como contacto. A cambio, al girar pasando por ese punto con una tecla mantenida se pierde el avance acumulado y puede faltar un paso.

**Comprobación.** `cargo test -p wacom-deck-core input` reproduce la secuencia del kernel. Con una PTH-460, mantener una tecla, girar cerca del extremo izquierdo y levantar el dedo. `wacom-deck watch` no debe mostrar un cambio de posición al levantarlo.

<a id="inc-023"></a>
## 2026-12-27 — INC-023 · La PTH-660 se apaga por Bluetooth aunque se esté usando

**Abierta, con tres causas identificadas.** El usuario comunica que la tableta se apaga durante el uso. El diario muestra dos cortes el 27 de diciembre, a las 23:31:22 y a las 23:42:19, tras 12 min 44 s y 9 min 29 s de conexión según el kernel. El primero coincide con la reconexión solicitada para aplicar la regla de udev y pudo ser manual. La batería marcaba 100 % a las 23:47.

La [ayuda de Wacom](https://101.wacom.com/UserHelp/en/Wireless_Bluetooth-IntuosPro_Full.htm) indica que por Bluetooth el dispositivo se apaga si el lápiz pasa 15 minutos inactivo. La opción «Wireless timeout» de su controlador lo desactiva. Usar solo el anillo o las teclas podría contar como inactividad, pero los tiempos observados son menores. No se conoce una forma documentada de cambiar esa opción desde Linux y no se escriben informes en la tableta para probar.

**Comprobación.** Al perder la conexión Bluetooth, el servicio anota en el diario la duración, el tiempo desde el último informe, el último uso del lápiz y del pad, y la batería. Consultar `journalctl --user -u wacom-deck.service -g "Bluetooth interrumpido"`. Unos 15 minutos sin lápiz apuntan al temporizador. Un corte con actividad reciente apunta a la radio, la batería o el firmware. Para conocer el motivo que recibe BlueZ, dejar abierto `gdbus monitor --system --dest org.bluez` y buscar la señal `Disconnected`.

**2026-12-27 — Corte capturado a las 23:56:21.** BlueZ informó de `org.bluez.Reason.Remote`: el cierre lo inició la tableta y no una pérdida de señal. Llevaba 13 min 29 s conectada y 14 s sin enviar informes, con el lápiz en proximidad en el último y la batería al 100 %. No encaja con 15 minutos sin lápiz. Falta que el usuario confirme si la apagó a mano.

**2026-12-28 — Dos cortes seguidos al reconectar.** El primero, a las 00:18:03, llegó 25 s después de instalar la regla de udev, cuando se pidió apagar y encender la tableta. Llevaba 3 min 12 s sin enviar informes y seguía conectada, así que ese tiempo de inactividad no basta para que se apague. Volvió a las 00:18:19 y se cortó otra vez a las 00:18:36, sin haber enviado ningún informe. Regresó a las 00:18:49. La batería marcaba 100 %. El usuario confirmó después que apagó la tableta las dos veces.

**2026-12-28 — Apagado sin tocarla.** El usuario indica que la tableta también se apagó enseguida sin tocarla ni acercar el lápiz, sin precisar la hora. El corte de las 23:56:21, tras 14 s sin informes, encaja con esa descripción. Después de las 00:18:49 no consta ningún corte y a las 00:25 seguía conectada. Si vuelve a parecer apagada, comprobar con `wacom-deck status` si mantiene la conexión, para distinguir un apagado real de unas luces atenuadas.

**2026-12-28 — Corte durante el uso a las 00:38:38.** El usuario lo relaciona con abrir el editor, pero la ventana del editor arrancó a las 00:39:12, con la tableta ya desconectada, y el editor no accede a ella. Llevaba 20 min conectada, el último informe, el lápiz y el pad tenían menos de un segundo y la batería marcaba 100 %. Es el primer corte registrado con uso simultáneo. Descarta la inactividad en este caso. No hay errores del kernel ni de BlueZ. Volvió a las 00:39:42. No se capturó el motivo del cierre. Wacom indica que el [botón de encendido](https://101.wacom.com/UserHelp/en/Features_IntuosPro2.htm) apaga la tableta al mantenerlo dos segundos, así que falta descartar una pulsación accidental. Para el siguiente corte se dejó un vigilante de solo lectura que anota el motivo de BlueZ y los últimos cambios del lápiz y del pad.

**2026-12-28 — Causa probable: mantener el centro del anillo.** En el corte de las 00:41:48 el centro figura pulsado desde las 00:41:45.657 y no llega a soltarse. El último informe es de las 00:41:48.672, 3,0 s después, y BlueZ recibe `org.bluez.Reason.Remote` a las 00:41:48.880. No hubo huecos de más de 0,2 s y la batería marcaba 100 %. Wacom indica que mantener ese botón [tres segundos](https://101.wacom.com/UserHelp/en/Features_IntuosPro2.htm) inicia el emparejamiento, lo que obliga a la tableta a cerrar la conexión. El corte de las 00:38:38 es compatible, porque el pad estaba en uso, pero no se registró qué control era. El de las 23:56:21, tras 14 s sin informes, no queda explicado. Wacom Deck contribuye al problema: propone mantener el centro para consultar el mapa y no avisa del límite. Falta repetirlo a propósito y usar la tableta sin mantener el centro.

**2026-12-28 — Repetido a las 00:43:04.** Tras reconectar a las 00:42:53, el centro se pulsó a las 00:43:00.909, sin lápiz ni otros controles, y no consta que se soltara. La tableta cerró la conexión 3,25 s después, frente a 3,22 s en la captura anterior, otra vez con `Reason.Remote`. Falta usarla un rato sin mantener el centro para comprobar que no hay otra causa.

**2026-12-28 — Corte sin ningún informe a las 00:44:26.** La tableta conectó a las 00:44:08.979 y cerró la conexión 17,3 s después (`Reason.Remote`) sin haber enviado ningún dato. El centro no figura pulsado, así que ese gesto no explica todos los cortes. Se parece al de las 00:18:36, unos 16 s después de conectar y también sin informes, y al de las 23:56:21, 14,2 s después del último informe. El usuario atribuyó el de las 00:18:36 a un apagado manual. Falta saber si apagó la tableta en este caso. Si no lo hizo, comprobar si se desconecta al quedar sin uso poco después de encenderla. Un periodo sin informes de 3 min 12 s antes de las 00:18:03 no provocó el corte por sí solo.

**2026-12-28 — Aviso para soltar el centro.** Por Bluetooth, mantener el centro ya no abre el mapa y muestra un aviso antes de la desconexión. Solo evita los cortes de ese tipo. El usuario cree que la tableta también se apaga si no recibe ninguna señal después de encenderla o conectarse. Encaja con el corte de las 00:44:26 y falta comprobarlo. Pendiente de instalar y probar en la tableta.

**2026-12-28 — Se apaga sola si no se usa al conectar.** El usuario la encendió y no la tocó. Conectó a las 00:48:41.622 y cerró la conexión a las 00:48:58.791, 17,2 s después y sin enviar ningún informe. A las 00:44:26 tardó 17,3 s. El usuario confirma que se apagó sola. Quedan identificadas dos causas: el centro mantenido unos 3,2 s y la falta de uso en los primeros 17 s. Falta comprobar que acercar el lápiz al conectar lo evita. El corte de las 23:56:21, 14,2 s después del último informe, sigue sin explicar.

**2026-12-28 — Conexión estable al usarla enseguida.** A las 00:52:26 la tableta conectó y envió el primer informe 2 s después. A la 01:08 seguía conectada, sin cortes. Apoya que el uso inicial evita el apagado de los 17 s. Es una sola sesión, así que la incidencia sigue abierta.

**2026-12-28 — Apagado tras 15 minutos sin uso.** La misma sesión terminó a la 01:22:57, después de 30 min 29 s. El último informe del lápiz era de la 01:07:57, 14 min 59 s antes, y el pad llevaba 15 min 0 s sin uso. BlueZ recibió `Reason.Remote` y la batería marcaba 98 %. Coincide con el temporizador de 15 minutos que documenta Wacom, así que es el comportamiento previsto de la tableta y no un fallo. Es la tercera causa identificada. Basta con encenderla y usarla. El corte de las 23:56:21 sigue sin explicar.

<a id="inc-022"></a>
## 2026-12-27 — INC-022 · El anillo Bluetooth cambia el LED pero no controla Krita

**Resuelta en la PTH-660.** El usuario veía cambiar el LED, pero el giro no modificaba el pincel y no podía usar el cambio de función. El servicio tenía teclado Rust y la tableta conectada. Faltaba autorizar la emisión para el modelo y transporte concretos. La observación permite calcular el modo, pero bloquea el envío de las teclas a Krita. El LED depende del hardware y no sirve para comprobar la salida.

Se creó el marcador de usuario `enable-PTH-660-bluetooth` y se reinició el servicio. El usuario confirmó en el lienzo que el giro cambia el tamaño de pincel, que aparece Zoom al pulsar y soltar el centro y que el giro controla el zoom. Hay una prueba de informes Bluetooth con pulsaciones repetidas del centro durante una sola pulsación física y giros en los dos sentidos. Quedan por verificar en hardware la rotación y las capas. Véase [Bluetooth](07-bluetooth.md).

**2026-12-27 — Reabierta.** Una nota posterior del usuario indica que el centro no cambia las funciones. No se ha encontrado un fallo en el lector ni en el motor, y las pruebas del cambio de modo pasan. El kernel avanza el LED con cada pulsación del centro, también si dura 500 ms o más o si Krita no tiene el foco. Wacom Deck solo cambia de función con una pulsación corta y un perfil activo. Al reconectar, el servicio conserva el modo aunque el LED se reinicie. Por Bluetooth el LED puede no coincidir con la función activa. Falta repetir la prueba con `wacom-deck watch` abierto y anotar la duración de la pulsación.

**2026-12-27 — Reproducida en una captura.** Entre las 23:52:33 y las 23:52:46, cuatro pulsaciones de 105 a 130 ms recorrieron los cuatro modos. Desde las 23:54:39, las 17 pulsaciones siguientes duraron entre 1080 y 1103 ms según los informes, y las tres anteriores al reinicio del servicio no cambiaron de modo. Una duración tan constante sugiere que la liberación llega tarde. Al superar los 500 ms de `ring.hold_ms`, Wacom Deck la interpreta como consulta del mapa. Falta capturar los informes completos para saber qué provoca el retraso.

**2026-12-27 — Solución provisional.** A propuesta del usuario se añade `[bluetooth] hold_ms`, con 1300 ms de fábrica, que sustituye a `ring.hold_ms` solo por Bluetooth. Una prueba reproduce las duraciones de 105, 1080 y 1103 ms y cambia de modo en las tres. A cambio, consultar el mapa con el centro requiere 1,3 s. Falta confirmarlo en la tableta.

**2026-12-28 — Causa localizada con btmon.** En las siete pulsaciones capturadas con el lápiz cerca se repite la misma secuencia. Al recibir la pulsación, el kernel envía en menos de 1 ms el informe 0x82 para cambiar el LED. Al enviar datos, Linux saca además el enlace del modo de bajo consumo (`Exit Sniff`). La tableta confirma la orden y deja de transmitir hasta que el enlace vuelve a ese modo, algo más de un segundo después. El hueco dura entre 1035 y 1062 ms, afecta también al lápiz y los informes de ese intervalo no llegan después. Fuera de los huecos llega un informe cada 11 ms. No es latencia de radio y un filtro de rebotes no lo corrige. Falta comprobar que desaparece al impedir el cambio automático del LED.

**2026-12-28 — Solución verificada en la tableta.** Con el avance automático del LED desactivado a mano, el usuario repitió la prueba de 45 s. Las 36 pulsaciones se recibieron bien: 15 con el lápiz lejos (de 35 a 169 ms) y 21 con el lápiz cerca (de 79 a 158 ms). El hueco máximo con el lápiz cerca bajó de unos 1060 ms a 20 ms. La ejecución anterior dio 26 de 26. Se añadió a la regla de udev el mismo cambio, solo para los modelos Bluetooth, y la espera de fábrica de `[bluetooth] hold_ms` baja a 500 ms. A cambio, el LED queda fijo por Bluetooth. La incidencia se cierra cuando se confirme la regla instalada tras reconectar.

**2026-12-28 — Resuelta.** Con la regla instalada y la tableta reconectada a las 00:18:49, los LED 2, 3 y 4 muestran `[none]` sin intervención manual y el primero sigue encendido. Es el mismo estado en el que se midieron las 36 pulsaciones correctas. Rotación y capas siguen pendientes de prueba física.

<a id="inc-021"></a>
## 2026-12-27 — INC-021 · El mapa de ExpressKeys no aparece por Bluetooth

**Diagnóstico inicial.** Se comunicó la ausencia del mapa. Durante el primer diagnóstico Linux no veía la tableta. Después de reconectarla, el servicio abrió el pad. La implementación de la candidata admite pulsación de ExpressKeys y pulsación prolongada del centro. El lector Bluetooth entrega siempre una máscara de contactos a cero. Apoyar el dedo sin pulsar no activa la espera del perfil.

**Comprobación.** Enfocar Krita y distinguir el contacto sin presión, la tecla pulsada y el centro mantenido durante más de 500 ms. Las pruebas sintéticas de Rust y QML verifican el mapa por pulsación y centro en solo lectura, y su ocultación al soltar o desconectar.

**2026-12-27 — Corrección instalada, pendiente de verificación física.** En los 175 informes observados por el usuario, el byte 283 alternó entre 00, 04 y 01 mientras el 282 seguía a cero. Se usa el 283 como máscara de contactos con el mismo orden de bits que en USB. Solo el 282 identifica pulsaciones de ExpressKeys. El motor aplica el tiempo configurado y cancela el aviso al retirar el dedo. Se reprodujeron los tiempos de la captura en pruebas, con 700 ms de espera y sin atajos. El registro no incluye una pulsación física que permita confirmar el orden de las teclas.

Reiniciar `wacom-deck.service`, enfocar el lienzo de Krita y comprobar que el mapa aparece al mantener el dedo un segundo sin apretar, que se resalta la tecla correcta y que se oculta al retirarlo.

**2026-12-27 — Resuelta.** El usuario confirmó que vuelve a aparecer el mapa de ExpressKeys por Bluetooth al apoyar el dedo. Se investigó por separado la salida del anillo en [INC-022](#inc-022).

<a id="inc-020"></a>
## 2026-12-27 — INC-020 · La PTH-660 Bluetooth se detecta pero el servicio no puede leerla

**Diagnóstico inicial.** El sistema identifica la PTH-660 Bluetooth (056a:0360) y su descriptor incluye los informes 0x80 y 0x81. El servicio registra un error de permisos al abrir hidraw. La regla instalada en /etc/udev/rules.d solo incluye la PTH-660 USB. La regla del proyecto incluye el ID Bluetooth correcto y pasa `udevadm verify`.

**2026-12-27 — Permisos resueltos.** Tras instalar la regla actualizada y reconectar la tableta, el diario de wacom-deck.service registró «Pad conectado · PTH-660 · bluetooth». La apertura funciona en solo lectura. Se sigue el problema del mapa en [INC-021](#inc-021).

<a id="inc-019"></a>
## 2026-12-27 — INC-019 · Publicación en GitHub sin conexión

**2026-12-27.** Al principio el repositorio no existía y el cliente gh no podía conectar con api.github.com. Después se verificó la existencia del repositorio público, se configuró el remoto y se incorporó el archivo de exclusiones del commit inicial. La primera escritura devolvió 403 porque el conector solo tenía acceso a una selección de repositorios. El paquete local funciona de forma independiente. Queda verificar el contenido publicado y la entrega preliminar.

**2026-12-27 — Código publicado.** Tras conceder acceso al conector se publicaron las fases en [main](https://github.com/Stevenjsg/wacom-deck) con el commit inicial intacto. Los 85 archivos de [a772302](https://github.com/Stevenjsg/wacom-deck/commit/a772302efb6eb088428bcf710808d2159c29382a) coinciden con la candidata. El acceso de escritura del conector está resuelto. Queda la [entrega preliminar](08-entrega.md#publicar-una-versión) porque el conector carece de operaciones para etiquetas y Releases y la terminal no resuelve los dominios de GitHub.

**2026-12-28 — Resuelta.** La candidata 1.0.0-rc.1 figura como versión preliminar en GitHub Releases. El script de publicación admite ya las versiones siguientes.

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

**Cierre previsto** — Arrancar la unidad en la sesión gráfica, ejecutar [watch](../README.es.md#servicio-de-usuario) y verificar el cambio a Krita, el regreso a la terminal, los contactos del pad y la reconexión USB. Comprobar la salida de `status --json`.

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

**Cierre previsto** — Ejecutar la [prueba del monitor](../README.es.md#probar-los-sensores-y-el-touch-ring) en la sesión con acceso al dispositivo y registrar el resultado.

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
