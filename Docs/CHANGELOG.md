# Historial de Wacom Deck

[English](en/CHANGELOG.md)

Al finalizar cada petición del proyecto, añadir una entrada al principio, incluso si solo hubo análisis o decisiones. Usar la fecha local de Madrid en formato AAAA-MM-DD y un título breve. Resumir el resultado, las comprobaciones y cualquier pendiente. Enlazar las [incidencias](INCIDENCIAS.md) relacionadas. Escribir la entrada en los dos idiomas.

## 2026-12-29 — Zona activa de la tableta

El editor tiene una página [Zona activa](04-lapiz.md#zona-activa) para que la tableta conserve la proporción de la pantalla o use toda la superficie. El servicio calcula la zona para cada modelo y la aplica en Hyprland sin editar sus archivos. Viene desactivada y permite recuperar los valores anteriores. La orden `wacom-deck area` indica si los trazos se deforman y el panel del lápiz dibuja la zona. El catálogo incluye las medidas de cada tableta. La configuración del usuario ya era correcta: 224 × 126 mm para su pantalla de 16:9. Pasaron las pruebas de Rust en ambos idiomas, las de Qt y los nueve scripts, con un Hyprland simulado. El usuario la instaló y la probó en Krita: con toda la tableta un círculo salió un 18 % más ancho y, al volver a los valores de Hyprland, salió redondo. Falta probarla con otra pantalla. No está incluida en la rc.4.

También se creó un perfil de Blender en el equipo del usuario, que no forma parte del repositorio.

## 2026-12-28 — Capturas en español actualizadas

Las capturas en español del editor, el mapa y el panel del lápiz muestran ya la interfaz actual, con la elección de acción por tecla y el botón «Krita…». Se dibujaron igual que las inglesas y con los mismos datos de ejemplo. Solo cambia la documentación.

## 2026-12-28 — Capturas en inglés en las guías

Las guías en inglés muestran ya la interfaz en inglés: editor, anillo, menú radial, prueba de lápiz, ajustes de Krita y panel del lápiz. Las imágenes se dibujaron fuera de pantalla con los componentes reales y datos de ejemplo. Las capturas en español del editor son de una versión anterior y no muestran la elección de acción por tecla. Solo cambia la documentación.

## 2026-12-28 — Comparación de la tableta con el catálogo

`wacom-deck devices` indica si los botones, anillos y diales que declara Linux [coinciden con el catálogo](06-modelos.md) y dónde comunicar una diferencia. No necesita permisos ni cambia los atajos. El catálogo coincide con capturas de una PTK670 y una CTL-4100 reales de la comunidad linuxwacom. No había captura de la PTH-460. Eso confirma el número de controles, no el sentido de giro ni la emisión de atajos. Pasaron 139 pruebas de Rust en cada idioma, 46 comprobaciones Qt y nueve scripts. El usuario lo comprobó con su PTH-660 por USB: 9 botones, un anillo y coincidencia con el catálogo. Se instaló en su equipo. No está incluido en la rc.4.

## 2026-12-28 — Referencias, licencias y ejemplos de Wacom

Se revisaron los ejemplos de Wacom para Linux y se compararon con el lector evdev. No se copió código. El protocolo de tabletas de Wayland no sirve para sustituir la lectura directa: Hyprland 0.57.2 no transmite el anillo y el protocolo no informa del dedo apoyado en una tecla. Quedan dos ideas sin hacer: consultar el estado al empezar y contrastar el catálogo con lo que declara la tableta. La página [Referencias y licencias](12-referencias.md) recoge los proyectos usados y consultados.

## 2026-12-28 — Descripción en GitHub y presentación del README

El repositorio no tenía descripción ni temas, así que apenas aparecía en el buscador de GitHub. Se añadieron una descripción en inglés y 20 temas. Los dos README empiezan ahora por lo que hace el programa, con Linux, Wayland e Intuos Pro en la primera frase, una imagen de los paneles y una lista de funciones. El README inglés usa capturas en inglés. Las imágenes se dibujaron fuera de pantalla con los paneles reales y datos simulados. Las guías en inglés conservan las capturas en español. El usuario puso la imagen en inglés como vista previa al compartir el enlace.

## 2026-12-28 — Registro de AUR cerrado

El usuario intentó crear su cuenta y AUR tiene los registros nuevos en pausa por una oleada de cuentas automáticas. Es temporal y no hay fecha. La reapertura se anunciará en [aur-general](https://lists.archlinux.org/mailman3/lists/aur-general.lists.archlinux.org/) y en las [noticias de Arch](https://archlinux.org/news/). La publicación en AUR queda a la espera de la cuenta y de decidir el nombre del paquete.

## 2026-12-28 — Instalación de la rc.4

La rc.4 quedó publicada en GitHub y se instaló en el equipo del usuario. Los dos servicios arrancaron, la PTH-660 conectó por USB y los ajustes y perfiles no cambiaron. Solo cambia la documentación.

## 2026-12-28 — Versión 1.0.0-rc.4

El usuario autorizó publicar la rc.4 en GitHub como versión preliminar. Reúne la interfaz en inglés, las correcciones de [INC-024](INCIDENCIAS.md#inc-024) a [INC-028](INCIDENCIAS.md#inc-028) y las pruebas añadidas desde la rc.3. Las novedades están en los dos idiomas y resumen también todo lo que incluye el programa. Pasaron 137 pruebas de Rust en cada idioma, 46 comprobaciones Qt y nueve scripts. Siguen pendientes [INC-023](INCIDENCIAS.md#inc-023), la comprobación de INC-024 en una PTH-460 y la publicación en AUR.

## 2026-12-28 — Mensaje de desconexión y aviso sobre los modelos

Al desconectar el cable, `wacom-deck pen` mostraba `Input/output error (os error 5)`. Ahora muestra «Tableta desconectada», igual que `wacom-deck monitor` y el diario del servicio. Los demás errores de lectura conservan su causa. Los dos README avisan de que el programa solo se ha usado en una PTH-660. `.gitignore` excluye las notas personales del usuario. Pasaron 137 pruebas de Rust en cada idioma, 46 comprobaciones Qt y nueve scripts. La desconexión se probó con un error real del sistema, no con la tableta. Se instaló en el equipo del usuario y se subió el código a `main`, sin publicar una versión nueva.

## 2026-12-28 — Instalación y prueba del monitor del lápiz

Se instaló la versión con los ocho huecos del informe de mutación cubiertos. Los dos servicios arrancaron y los ajustes y perfiles no cambiaron. El usuario confirmó en la PTH-660 por USB que `wacom-deck pen` se pausa, se reanuda y termina al desconectar el cable. Se cerró [INC-028](INCIDENCIAS.md#inc-028). Solo cambia la documentación.

## 2026-12-28 — Pruebas de los clientes de la línea de comandos

Se cubrió el hueco 4, el último del [informe de mutación](11-pruebas-de-mutacion.md#seguimiento). `status`, `watch`, `monitor` y `pen` se prueban con un servicio y una tableta simulados. Apareció un fallo real: `wacom-deck pen` podía recibir tarde los cambios de los ajustes y quedarse colgado al cerrarse ([INC-028](INCIDENCIAS.md#inc-028)). En los cinco archivos se detectan 208 de 220 errores, antes 71 de 218. Tres pruebas nuevas fallaban al azar con el equipo cargado y se corrigieron antes de medir. Pasaron 135 pruebas de Rust, 46 comprobaciones Qt y nueve scripts. Falta comprobar INC-028 con la tableta. La versión instalada no incluye estos cambios.

## 2026-12-28 — Pruebas del cambio de emisor y del arranque del panel

Se cubrió el hueco 6 del [informe de mutación](11-pruebas-de-mutacion.md#seguimiento). Las pruebas incumplen cada requisito por separado y comprueban que `wacom-deck output rust` no toca nada, y que recupera Python si algo falla a medias. En `switch-output.sh` se detectan 116 de 125 errores, antes 68, y en `start-panel.sh`, 17 de 18, antes 9. No aparecieron fallos en los scripts. Pasaron 107 pruebas de Rust y nueve scripts, con dispositivos y procesos simulados. Queda el hueco 4.

## 2026-12-28 — Pruebas de validación y de finales de línea

Se cubrieron los huecos 7 y 8 del [informe de mutación](11-pruebas-de-mutacion.md#seguimiento). Las pruebas comprueban el mensaje exacto de cada perfil inválido y que el editor conserva los archivos de Windows y los que no acaban en salto de línea. Aparecieron dos fallos: el editor perdía los comentarios con comillas ([INC-026](INCIDENCIAS.md#inc-026)) y un perfil clásico con tipos incorrectos mostraba un error interno ([INC-027](INCIDENCIAS.md#inc-027)). Se detectan los 116 errores de `decode.py`, antes 99 de 118, y 78 de 81 en `editor.py`, antes 68. Se corrigió también el fallo ocasional de `tests/models.sh` y `tests/editor.sh`. Pasaron 107 pruebas de Rust y nueve scripts. Quedan los huecos 4 y 6.

## 2026-12-28 — Pruebas de los scripts de publicación

Se cubrió el hueco 5 del [informe de mutación](11-pruebas-de-mutacion.md#seguimiento). Las pruebas comprueban que un correo personal, otra cuenta, un repositorio privado o una suma incorrecta impiden publicar sin cambiar nada en GitHub ni en AUR. `publish.sh` verificaba las sumas públicas después de subir la etiqueta y ahora lo hace antes ([INC-025](INCIDENCIAS.md#inc-025)). Se detectan 52 de 56 errores en `publish.sh`, antes 39, y 44 de 45 en `aur.sh`, antes 30. Pasaron 103 pruebas de Rust, 46 comprobaciones Qt y nueve scripts. No se publicó nada. Quedan los huecos 4, 6, 7 y 8.

## 2026-12-28 — Lectura evdev de la PTH-460, la PTK670 y la CTL-4100

Se cubrió el hueco 2 del [informe de mutación](11-pruebas-de-mutacion.md#seguimiento) con las secuencias del controlador de Linux. Apareció un fallo real en la PTH-460: con una tecla pulsada, levantar el dedo del anillo podía emitir atajos, y abrir el menú radial y soltar ejecutaba una acción sin elegirla. Se corrigió en [INC-024](INCIDENCIAS.md#inc-024). Se detectan 61 de 62 errores en `input.rs`, antes 24 de 56. Pasaron 103 pruebas de Rust, 46 comprobaciones Qt y nueve scripts. Falta comprobarlo con una PTH-460. No cambia nada en la PTH-660.

## 2026-12-28 — Pruebas del permiso y del servicio

Se cubrieron los huecos 1 y 3 del [informe de mutación](11-pruebas-de-mutacion.md#seguimiento). Las pruebas comprueban que una tableta sin permiso no emite teclas y que las pulsadas se sueltan al perder el foco, desconectar o recargar. El bucle del servicio recibe la salida de teclas por una interfaz para poder probarlo sin crear un teclado, sin cambios en su comportamiento. En el archivo principal del servicio se detectan 21 de 24 errores, antes 2. Pasaron 96 pruebas de Rust, 46 comprobaciones Qt y nueve scripts. Quedan los demás huecos del informe.

## 2026-12-28 — Pruebas de mutación

Se introdujeron 2468 errores válidos en Rust, Python, QML y los scripts, y las pruebas detectaron 1431, el 58 %. El motor, los perfiles y el guardado están bien cubiertos. El servicio, la lectura evdev, el permiso para tabletas sin verificar y las comprobaciones de publicación tienen huecos. El [informe](11-pruebas-de-mutacion.md) los detalla. Se corrigió un fallo ocasional de `tests/i18n.sh`, que está también en `tests/models.sh` y `tests/editor.sh`. No se añadieron pruebas nuevas. Quedan pendientes esos huecos.

## 2026-12-28 — Interfaz y documentación en español e inglés

La interfaz, la línea de comandos, el servicio, los scripts de instalación y el perfil inicial están en los dos idiomas. Se sigue el idioma de la sesión o se elige en **Ajustes globales**, con `[ui] language`, y el panel cambia al guardar. El README principal pasa a estar en inglés y el español se conserva en [README.es.md](../README.es.md). Toda esta carpeta tiene su versión en [inglés](en/CHANGELOG.md). Las capturas siguen en español. Se añadió un aviso de que el proyecto es independiente de Wacom. `tests/i18n.sh` comprueba los textos sin traducir, los enlaces y que ambas documentaciones tengan las mismas secciones. Una prueba en Quickshell encontró que un `qmldir` incompleto impedía cargar la interfaz, algo que las pruebas Qt no detectan. Se anotó otro apagado en [INC-023](INCIDENCIAS.md#inc-023). Pasaron 82 pruebas de Rust en cada idioma, 46 comprobaciones Qt y nueve scripts. Se instaló en el equipo del usuario con el idioma fijado en español, y los dos servicios arrancaron sin errores. Falta comprobarlo con la tableta conectada. Falta decidir si se mantiene el nombre antes de publicar en AUR.

## 2026-12-28 — Versión 1.0.0-rc.3 y fase 10 · AUR

El usuario confirmó que el menú radial funciona en la tableta. Eligió la licencia GPL-3.0-or-later y autorizó publicar la rc.3. La receta declara la licencia y descarga el código de GitHub. `packaging/aur.sh` prepara `PKGBUILD` y `.SRCINFO`, y solo sube con `--push` ([guía](10-aur.md)). Pasaron 77 pruebas de Rust, 41 comprobaciones Qt y ocho scripts. Falta la cuenta de AUR del usuario para subir el paquete.

## 2026-12-28 — Primer menú radial en el perfil del usuario

Se configuró en la tecla 7 de Krita un menú de ocho sectores, con copia previa del perfil. La selección a mano alzada no tiene atajo de fábrica en Krita 6.0.5, así que se eligió F7, libre en Krita y en Hyprland. El usuario debe asignarlo en Krita. La simulación recorre los ocho sectores con el atajo esperado. Falta la prueba con la tableta.

## 2026-12-28 — Corte por Bluetooth durante el uso

Se analizó el corte de las 00:38:38. El editor se abrió 34 s después, así que no lo causó. La tableta estaba en uso, lo que descarta la inactividad en este caso. Se anotó en [INC-023](INCIDENCIAS.md#inc-023) y se preparó una captura del siguiente corte. Una captura del corte siguiente, a las 00:41:48, muestra el centro del anillo mantenido 3 s, el gesto de emparejamiento de la tableta. El corte se repitió a las 00:43:04 con el mismo gesto y el mismo intervalo. Otro corte, a las 00:44:26, llegó sin ningún informe y no se explica por ese gesto. A petición del usuario, mantener el centro por Bluetooth deja de abrir el mapa y muestra un aviso para soltarlo, también sin perfil. Pasaron 77 pruebas de Rust, 41 comprobaciones Qt y siete scripts. Una prueba del usuario confirmó otra causa: la tableta se apaga sola unos 17 s después de conectar si no se usa. Se incluyó en el mismo commit que el menú radial. Falta probar el aviso en la tableta.

## 2026-12-28 — Fase 9 · Menú radial

Una ExpressKey puede abrir un [menú radial](09-menu-radial.md) de dos a ocho acciones por perfil. Se elige con el anillo o los diales y se ejecuta al soltar. El centro cancela. Se añadieron la página del editor, `wacom-deck preview --menu` y el menú en `status`, `watch`, `monitor` y `simulate`. El editor ya puede retirar secciones completas de un perfil. Pasaron 75 pruebas de Rust, 40 comprobaciones Qt y siete scripts, y el panel se abrió en la sesión con datos simulados. Queda la prueba con la tableta. Se publicó antes la [1.0.0-rc.2](https://github.com/Stevenjsg/wacom-deck/releases/tag/v1.0.0-rc.2), que no incluye el menú.

## 2026-12-28 — Versión 1.0.0-rc.2

Se preparó la segunda candidata con las mejoras de Bluetooth. El script de publicación deja de estar limitado a la rc.1. Añade a GitHub los commits nuevos por separado y con el correo privado, y rechaza etiquetas repetidas o cambios ajenos en `main`. La prueba simulada cubre esos casos. Se cerró [INC-019](INCIDENCIAS.md#inc-019) y se ordenaron las fases 9 y 10. Consulta la [entrega](08-entrega.md).

## 2026-12-28 — Corte de datos al pulsar el centro por Bluetooth

Una captura con btmon mostró que el cambio automático del LED detiene los informes de la PTH-660 cerca de un segundo, también los del lápiz. La regla de udev desactiva ese avance por Bluetooth y el LED queda fijo. El usuario comprobó el cambio a mano con 36 pulsaciones correctas de 36. La espera de fábrica de `[bluetooth] hold_ms` pasa de 1300 a 500 ms ([INC-022](INCIDENCIAS.md#inc-022)). Pasaron 67 pruebas de Rust, 34 comprobaciones Qt, siete scripts y la verificación de la regla. El usuario instaló la regla y se comprobó que se aplica sola al reconectar. Se cerró INC-022. Se anotaron dos cortes seguidos en [INC-023](INCIDENCIAS.md#inc-023).

## 2026-12-27 — Espera propia del centro por Bluetooth

Se añadió `[bluetooth] hold_ms` a los ajustes globales, los perfiles y el editor. Vale 1300 ms de fábrica y evita que una pulsación breve se interprete como larga cuando la tableta avisa tarde de que se ha soltado el centro ([INC-022](INCIDENCIAS.md#inc-022)). Por USB se conservan los 500 ms. Una captura mostró también que la tableta inició el corte de las 23:56:21 ([INC-023](INCIDENCIAS.md#inc-023)). Pasaron 67 pruebas de Rust, 34 comprobaciones Qt y siete scripts. Queda la comprobación física.

## 2026-12-27 — Batería por Bluetooth y registro de los cortes

El mapa, `wacom-deck status` y `wacom-deck watch` muestran la batería cuando la tableta usa Bluetooth. El mapa la resalta con un 20 % o menos sin cargar. El servicio anota la inactividad del lápiz y del pad en cada corte para investigar [INC-023](INCIDENCIAS.md#inc-023). Se reabrió [INC-022](INCIDENCIAS.md#inc-022) por la nota del usuario sobre el botón central. Pasaron 66 pruebas de Rust, 34 comprobaciones Qt y siete scripts. El análisis QML mantiene dos avisos sobre PanelWindow. Quedan la instalación, la comprobación en la tableta y la causa del apagado.

## 2026-12-27 — Atajos del anillo habilitados en la PTH-660 Bluetooth

Se habilitó la salida nativa únicamente para la combinación experimental PTH-660 Bluetooth con el marcador de usuario correspondiente. Tras reiniciar el servicio, el usuario confirmó el giro para el tamaño del pincel, el paso a Zoom con el centro y el giro para el zoom. Se cerraron [INC-021](INCIDENCIAS.md#inc-021) e [INC-022](INCIDENCIAS.md#inc-022). Pasaron 63 pruebas de Rust, 33 comprobaciones Qt y siete scripts. El análisis QML mantiene dos avisos sobre PanelWindow. Se probaron los cuatro modos en simulación. Queda probar rotación y capas en la tableta.

## 2026-12-27 — Contacto de ExpressKeys por Bluetooth en la PTH-660

La captura del usuario mostró actividad en el byte 283 sin pulsaciones en el 282. Se corrigieron el lector y la simulación del mapa. Una prueba que fallaba con la versión anterior reproduce los tiempos de contacto de la captura. Con 700 ms de espera, el gesto de 900 ms muestra el mapa y el de 500 ms se cancela sin atajos. Se verificaron 62 pruebas Rust, 33 comprobaciones Qt y siete scripts. Se actualizaron los dos ejecutables de usuario. Quedan el reinicio del servicio desde la sesión gráfica y la comprobación física de [INC-021](INCIDENCIAS.md#inc-021).

## 2026-12-27 — Diagnóstico del mapa de ExpressKeys por Bluetooth

La regla actualizada y la reconexión resolvieron [INC-020](INCIDENCIAS.md#inc-020). Se abrió [INC-021](INCIDENCIAS.md#inc-021). La candidata reconoce la pulsación y el centro mantenido, pero descarta el contacto sin pulsar por Bluetooth. Se añadieron pruebas de sesión y panel en modo de lectura. Pasaron 60 pruebas Rust, 33 comprobaciones de Qt y siete scripts. Falta comparar la señal física de dos teclas para comprobar si se puede recuperar el contacto. No se modificaron el servicio instalado ni los permisos.

## 2026-12-27 — Detección física de la PTH-660 por Bluetooth

La versión 1.0.0-rc.1 reconoce la PTH-660 sin cable y el descriptor HID esperado. La regla instalada todavía solo cubre USB. Se registró el bloqueo de lectura en [INC-020](INCIDENCIAS.md#inc-020). Pasaron las tres pruebas sintéticas Bluetooth y la verificación de la regla actualizada. No se cambiaron permisos ni se activaron atajos.

## 2026-12-27 — Código publicado en GitHub y revisión de la candidata

Se publicaron los commits por fase en [Stevenjsg/wacom-deck](https://github.com/Stevenjsg/wacom-deck) conservando el commit inicial. Se verificó el árbol completo de [a772302](https://github.com/Stevenjsg/wacom-deck/commit/a772302efb6eb088428bcf710808d2159c29382a) frente a la candidata local. Se actualizó [INC-019](INCIDENCIAS.md#inc-019). Queda crear la etiqueta remota y la versión preliminar desde una conexión con acceso a GitHub Releases.

Pasaron 59 pruebas de Rust, 32 comprobaciones de Qt y siete scripts. La prueba de publicación verifica además que se puede etiquetar la revisión ya comprobada sin alterar los cambios posteriores de main y que se rechaza una revisión con contenido diferente.

## 2026-12-27 — Repositorio público y conservación del commit inicial

Se comprobó la visibilidad de [Stevenjsg/wacom-deck](https://github.com/Stevenjsg/wacom-deck), se configuró origin y se conservó el .gitignore del repositorio. La publicación encontró una restricción de acceso del conector en [INC-019](INCIDENCIAS.md#inc-019). El séptimo script de integración comprueba en un remoto local que se conserva el historial y que cualquier cambio independiente impide publicar.

## 2026-12-27 — Fase 8 · Paquete de Arch y entrega pública autorizada

Se preparó [1.0.0-rc.1](08-entrega.md) con instalación local y de sistema, inicialización sin sobrescribir perfiles, receta de Arch, fuentes y sumas de verificación. Se corrigió la presentación de los diales en [INC-018](INCIDENCIAS.md#inc-018). Se autorizó un repositorio público en GitHub. La publicación está bloqueada por [INC-019](INCIDENCIAS.md#inc-019). Se reserva el binario de esta máquina para uso local y se prepara la publicación del código y la receta con el correo de privacidad de GitHub.

Pasaron 59 pruebas Rust, 32 comprobaciones de Qt contando inicio y cierre y seis scripts de integración. Se probó el paquete extraído con configuración temporal. El análisis estático QML conserva dos avisos sobre PanelWindow. Se instalaron los archivos de usuario y se verificó la integridad de los ajustes y perfiles de Wacom Deck y Krita. Falta reiniciar los servicios desde la sesión real por [INC-005](INCIDENCIAS.md#inc-005), repetir la suspensión y validar el hardware experimental.

## 2026-12-27 — Fase 7 · Bluetooth experimental

Se añadió [lectura Bluetooth](07-bluetooth.md) del pad y el lápiz de la PTH-660 y la PTH-860. Los atajos requieren activación por transporte. Se probaron informes sintéticos válidos, truncados, con identificador incorrecto, fuera de rango y de salida del lápiz. Falta la comprobación física.

## 2026-12-27 — Recuperación tras suspensión y catálogo de tabletas

Se guardaron [INC-016 e INC-017](INCIDENCIAS.md#inc-016). La fase 5.1 renueva la entrada y el foco al reanudar, vuelve a crear la superficie del mapa y espera al socket de Wayland. Queda probar una suspensión real con Krita abierta.

La [fase 6](06-modelos.md) incorpora cinco disposiciones, lectura evdev para tres de ellas, editor y asignaciones por modelo. Solo la PTH-660 USB emite atajos sin habilitar expresamente el modelo en modo nativo. Pasaron las pruebas de perfiles, simulación y QML.

## 2026-12-23 — Compatibilidad con otros modelos y revisión de la reanudación

El usuario dibujó varias horas sin errores graves. Se documentó la [propuesta para admitir más tabletas](06-modelos.md) tras revisar el código y contrastar las fichas locales de libwacom. Se propone conservar la PTH-660 USB como referencia, validar primero la PTH-860 USB y probar diseños con botones y diales distintos.

Se registró el fallo de las vistas previas al volver a Krita en [INC-016](INCIDENCIAS.md#inc-016). Los diarios muestran además un fallo recuperable de Quickshell al iniciar sesión, registrado por separado en [INC-017](INCIDENCIAS.md#inc-017). Se preparó una prueba para distinguir foco, entrada y panel. Solo se modificó documentación.

## 2026-12-21 — Commit de la fase 5 y prueba de dibujo en Krita

Se incluyeron la creación de perfiles, la corrección del selector ([INC-015](INCIDENCIAS.md#inc-015)), la prueba de presión y los ajustes reversibles de Krita. Pasaron las 51 pruebas de Rust, los 21 casos QML, los tres scripts de integración y la comprobación de formato. El usuario va a probar la tableta durante una sesión de dibujo. La fase 5 sigue en validación, sin nuevas incidencias comunicadas.

## 2026-12-21 — Fase 5 · Curva y botones reversibles en Krita

Tras la prueba favorable del editor se instaló la [integración con Krita](04-lapiz.md#guardar-en-krita). En **Prueba de lápiz → Krita…** se puede aplicar la curva global y activar una copia del perfil de entrada con acciones para los clics derecho y central. Cada sección tiene su propio control para deshacer. El editor verifica que Krita esté cerrado, rechaza conflictos y guarda los valores de recuperación antes de publicar el cambio. El servicio sigue sin emitir eventos de lápiz.

Pasaron 51 pruebas Rust, 21 casos QML, los tres scripts de integración, formato, Clippy, qmllint y la validación del lanzador. Quickshell aplicó y revirtió los dos cambios en una copia de la configuración. Se comprobó la lectura de las nuevas asignaciones con kreadconfig6 y la restauración byte a byte. Se verificaron los archivos instalados y las sumas de los cuatro archivos reales de configuración. No se modificaron los ajustes del usuario. Queda la prueba en el lienzo real por la limitación del entorno de [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-21 — Fase 5 · Creación de perfiles y prueba de presión

Se actualizó [el editor](05-editor.md) y el ejecutable de usuario. **+** prepara un borrador con los controles del perfil seleccionado. Se pueden añadir clases de ventanas abiertas de Hyprland. Rust valida el conjunto y publica el archivo sin reemplazar otro existente. Se corrigió la selección del perfil nuevo en [INC-015](INCIDENCIAS.md#inc-015).

**Prueba de lápiz** permite comparar trazos con la referencia guardada de Krita y una curva temporal por tramos. La instalación sigue mostrando 700 ms y la referencia del 40 % al 58 %. Se verificaron las sumas de los ajustes y el perfil de Wacom Deck y de los dos archivos de Krita.

Pasaron 47 pruebas Rust, 20 casos QML, los dos scripts de integración, formato, Clippy, qmllint y la validación del lanzador. Se probó Quickshell fuera de pantalla en tema claro y oscuro con archivos temporales. Por la restricción de [INC-005](INCIDENCIAS.md#inc-005), la lista de ventanas se simuló. Queda verificar la sesión gráfica y la tableta física, identificar las acciones de los botones y aplicar la curva de forma reversible en Krita.

## 2026-12-21 — Commit del editor de perfiles y ajustes

Se incluyeron el editor gráfico, el lanzador, la guía y la corrección del contraste de los desplegables ([INC-014](INCIDENCIAS.md#inc-014)). Pasaron las 47 pruebas Rust, los 17 casos QML, las pruebas de guardado y cambio de emisor y las comprobaciones de formato, Clippy, QML y del lanzador. La creación de perfiles y la edición de los botones y la curva del lápiz siguen pendientes en la fase 5.

## 2026-12-21 — Contraste de los desplegables y confirmación del guardado

El usuario confirmó el guardado en el editor. Se corrigió [INC-014](INCIDENCIAS.md#inc-014) en los selectores de aplicación y monitor del lápiz. Se comprobó el cambio de tema con las listas abiertas en una sesión de prueba fuera de pantalla. Pasaron 17 casos QML, el análisis de los componentes y las pruebas de guardado. Se instaló la corrección sin modificar los perfiles ni los ajustes.

## 2026-12-21 — Fase 5, primera versión del editor gráfico

Tras el commit `150cdd9` se instaló [el editor](05-editor.md) con acceso desde el menú o `wacom-deck edit`. Edita los perfiles existentes, las ocho ExpressKeys, los cuatro modos del anillo, los tiempos y el monitor del lápiz. El guardado valida todos los perfiles, detecta modificaciones externas y crea una copia antes del reemplazo.

Pasaron 47 pruebas Rust, 16 casos QML, formato, Clippy, la validación del lanzador y los dos scripts de prueba. Se probó la ventana fuera de pantalla con archivos temporales, incluido el rechazo de una tecla desconocida y dos guardados posteriores. Se verificó que el perfil de Krita y los ajustes locales permanecen intactos. Queda la prueba en la sesión gráfica por la limitación de [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-21 — Validación y commit de los ajustes

El usuario confirmó que los ajustes funcionan en su sesión. Se verificó que el perfil de Krita hereda el tiempo de contacto local de 700 ms. La [plantilla](../packaging/settings.toml) conserva el valor predeterminado de 1000 ms. Se documentó la comprobación en [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-21 — Ajustes globales, excepciones por perfil y recarga automática

Se instaló [settings.toml](../packaging/settings.toml) con 1000 ms para las ExpressKeys, 500 ms para el centro, 1500 ms para el aviso y el monitor del lápiz habilitado. Se hizo una copia del perfil de Krita en la carpeta de copias de Wacom Deck y se verificó que conserva todas las asignaciones al heredar el tiempo del centro. Los comandos `wacom-deck settings` y `wacom-deck settings krita` muestran los ajustes guardados. El servicio comunica los valores efectivos al panel.

Pasaron 47 pruebas Rust y 13 casos QML, formato, Clippy, la simulación del cambio de emisor y la vista previa fuera de pantalla con duración personalizada. Se probaron el reemplazo de archivos, el rechazo de ajustes inválidos, la recuperación al corregirlos y la conservación del modo y los gestos en curso al cambiar los tiempos. La activación en la sesión gráfica queda pendiente por [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-21 — Consulta sobre los tiempos de espera

Se revisaron el perfil instalado de Krita, el motor Rust y el panel QML. Solo la pulsación larga del centro se configura desde el perfil TOML mediante `ring.hold_ms`. La espera de las ExpressKeys y la duración del aviso del anillo siguen en el código. No se modificaron los ajustes.

## 2026-12-21 — Un segundo de contacto para abrir el mapa de ExpressKeys

El motor espera 1000 ms de contacto continuo en una misma tecla. Los atajos siguen respondiendo al pulsar y el centro conserva los 500 ms de Krita. Se añadió `wait:MS` al simulador y se verificó la diferencia entre 999 y 1000 ms. Pasaron 41 pruebas Rust, 12 casos QML, formato, Clippy y ambas vistas previas en JSON. Los binarios están instalados. Queda reiniciar el servicio en la sesión gráfica según [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-21 — Commit de la fase 4 y comprobación del aviso

Se comprobó el umbral del perfil de Krita. En la simulación, soltar a los 499 ms cambió a Zoom y mantener el centro 500 ms abrió el mapa sin avanzar. El aviso dura 1,5 segundos y solo aparece al cambiar de modo con el teclado Rust activo y el mapa oculto. Pasaron 38 pruebas Rust, 12 casos QML, formato, Clippy, la simulación de cambio de emisor y la secuencia de vista previa. Queda por comprobar la sincronización del LED tras una pulsación larga en [INC-012](INCIDENCIAS.md#inc-012).

## 2026-12-21 — Validación del indicador del Touch Ring

El usuario confirmó la orientación del indicador. Se cerró [INC-013](INCIDENCIAS.md#inc-013) y se marcó el aviso como completado. La sincronización física tras una pulsación larga sigue pendiente de verificación en [INC-012](INCIDENCIAS.md#inc-012).

## 2026-12-21 — Orientación del indicador según los LED de la PTH-660

Se corrigió [INC-013](INCIDENCIAS.md#inc-013). El indicador empieza abajo a la izquierda y avanza en sentido horario. Se instaló el componente QML, se actualizó la captura y se comprobaron visualmente los cuatro modos. Pasaron los 12 casos de interfaz y el análisis de `RingNotice.qml` con `qmllint`. El reinicio del panel desde este entorno quedó bloqueado por [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-21 — Inicio de la fase 4 y aviso del Touch Ring

Se registró el cierre del lápiz en el commit `4187a8d`. Se corrigió el reinicio del motor por cambios de título ([INC-011](INCIDENCIAS.md#inc-011)). El panel muestra el modo durante 1,5 segundos al soltar el centro tras una pulsación breve. Se añadieron `wacom-deck preview --ring`, `wacom-deck led` y la sincronización del selector cuando el teclado Rust tiene permiso de escritura.

Pasaron 38 pruebas Rust, 11 casos QML, formato, Clippy, la comprobación de los componentes QML nuevos y la simulación del cambio de emisor. Se renderizaron fuera de pantalla los cuatro modos de Krita. Los binarios y el panel se instalaron localmente. Quedan pendientes el [reinicio en la sesión gráfica](INCIDENCIAS.md#inc-005) y la [validación física del LED](INCIDENCIAS.md#inc-012).

## 2026-12-21 — Cierre de la fase 3 del lápiz

Se cerró [INC-010](INCIDENCIAS.md#inc-010) tras la confirmación del usuario sobre la presión, la goma y la posición del botón 1 junto a la punta. Se actualizó la [guía del lápiz](04-lapiz.md) y se marcó el diagnóstico como completado en la hoja de ruta. Se mantienen los ajustes de Krita.

## 2026-12-21 — Panel del lápiz y botones laterales verificados

El usuario confirmó que `wacom-deck pen --panel` se muestra correctamente y señala las pulsaciones de los botones laterales. El aviso de Qt coincide con [INC-008](INCIDENCIAS.md#inc-008). Quedan por confirmar la presión, la goma y la numeración física de los botones en [INC-010](INCIDENCIAS.md#inc-010).

## 2026-12-21 — Prioridades para la fase 4

Se propuso verificar primero si los cambios de título en Krita interrumpen los atajos mantenidos o el giro del anillo ([INC-011](INCIDENCIAS.md#inc-011)). En la misma sesión se puede completar la [prueba del lápiz](INCIDENCIAS.md#inc-010). La siguiente integración prevista es el aviso de modo del Touch Ring durante 1,5 segundos y la evaluación de los LED físicos. No se modificó el código.

## 2026-12-20 — Revisión del proyecto

Se revisaron los tres paquetes Rust, los scripts de empaquetado, las unidades de systemd y el modelo QML. Pasaron las pruebas del espacio de trabajo, Clippy sin avisos y el control de formato. Se registró [INC-011](INCIDENCIAS.md#inc-011): un cambio de título en la ventana activa puede soltar los atajos mantenidos. No se modificó el código.

## 2026-12-20 — Commit del monitor del lápiz

Se incluyeron el lector USB en Rust, el panel de Quickshell, la simulación, las pruebas y la documentación de la fase 3. Pasaron las 34 pruebas Rust, los siete casos QML, el control de formato, Clippy y la simulación de cambio de emisor. La validación en Krita sigue pendiente en [INC-010](INCIDENCIAS.md#inc-010).

## 2026-12-20 — Primera prueba del lápiz en terminal

El usuario indica que `wacom-deck pen` parece funcionar correctamente. Sigue abierta [INC-010](INCIDENCIAS.md#inc-010) para verificar el panel sobre Krita, la goma y la correspondencia de los botones laterales.

## 2026-12-20 — Fase 3, monitor USB del lápiz

Se instaló [el monitor del lápiz](04-lapiz.md) para terminal, JSON y panel de Quickshell con simulación. Muestra presión, proximidad, contacto, posición, inclinación, distancia, goma y botones laterales. El servicio y los ajustes de Krita se mantienen intactos. Pasaron 34 pruebas Rust, siete casos QML, formato, Clippy, la simulación del cambio de emisor y la comprobación de la salida JSON. Se capturó el panel fuera de pantalla. La prueba física queda pendiente en [INC-010](INCIDENCIAS.md#inc-010).

## 2026-12-20 — Plan de fases restantes

Se ordenó la [hoja de ruta](03-desarrollo.md) en cuatro fases pendientes para la aplicación ampliada. Se agruparon el aviso del dial y la evaluación de los LED físicos. No se modificó el código.

## 2026-12-20 — Confirmación del teclado Rust y capacidades del lápiz

Se cerró [INC-009](INCIDENCIAS.md#inc-009) tras la confirmación del usuario y la revisión del diario del servicio. El dispositivo Pen anuncia presión, distancia, inclinación en dos ejes, contacto, goma y botones laterales. Se propone medirlos en directo antes de editar la curva o las acciones. No se modificaron los ajustes de entrada.

## 2026-12-20 — Documentación y verificación de la fase 2

Se completó la [guía de pruebas en Krita y recuperación](03-desarrollo.md#comprobación-en-krita-y-recuperación) y se incorporó el plan del lápiz al índice. Se verificaron los enlaces locales, el formato, Clippy, 29 pruebas Rust, cuatro casos QML y la simulación de migración y recuperación. Sigue pendiente la activación del teclado nativo en la sesión gráfica según [INC-009](INCIDENCIAS.md#inc-009).

## 2026-12-20 — Fase 2, teclado Rust y transición reversible

Se instaló la salida de atajos de libevdev y uinput, con liberación de teclas al desconectar o perder el foco. El panel muestra el modo que utiliza el teclado Rust cuando está activo. Se añadieron los comandos de cambio de emisor y una [propuesta para editar el lápiz](04-lapiz.md). Pasaron 29 pruebas Rust, cuatro casos QML y la prueba simulada de transición y recuperación. La activación en la sesión gráfica queda pendiente en [INC-009](INCIDENCIAS.md#inc-009). El script anterior sigue enviando atajos y no se cambiaron los ajustes de Krita.

## 2026-12-20 — Validación del mapa en Krita y planificación del dial

Se cerró [INC-007](INCIDENCIAS.md#inc-007) tras la prueba del usuario. Python avanza de modo al pulsar el centro y Rust lo hace al soltar una pulsación corta. Se propone unificar el envío de atajos y el estado del dial en Rust antes de activar el indicador. No se modificaron los procesos activos.

## 2026-12-20 — Verificación de la vista previa y diagnóstico del portal

El usuario confirmó la vista previa del panel de `0157f9a`. Se revisaron los registros de Quickshell y systemd. Las dos configuraciones cargaron antes del aviso de Qt. Se actualizaron [INC-007](INCIDENCIAS.md#inc-007) e [INC-008](INCIDENCIAS.md#inc-008) sin cambiar la configuración del escritorio.

## 2026-12-20 — Panel de ExpressKeys y vista previa

Se guardó la base en `2c9d5e1`. Se añadió el mapa en Quickshell con colores de Omarchy, contacto y pulsación diferenciados, posición del anillo y el comando `wacom-deck preview`. Se instaló y habilitó la unidad de usuario del panel. Pasaron 25 pruebas Rust y tres casos QML. Se revisó la [captura simulada](expresskeys.png) con el perfil de Krita. Queda comprobar la capa Wayland en [INC-007](INCIDENCIAS.md#inc-007) y sincronizar el modo antes de mostrarlo.

## 2026-12-20 — Confirmación de watch y propuesta del panel flotante

El usuario confirmó la corrección de [INC-006](INCIDENCIAS.md#inc-006). Se propone empezar por el mapa de ExpressKeys en Quickshell y comprobar la sincronización del dial con el emisor de atajos antes de mostrar su modo.

## 2026-12-20 — Eliminación de líneas repetidas en watch

Se reprodujo y corrigió [INC-006](INCIDENCIAS.md#inc-006). Se actualizó el binario de la CLI sin reiniciar el servicio. Pasaron 25 pruebas y Clippy. Una prueba con flujo abierto confirmó que la primera línea y los cambios visibles aparecen de inmediato.

## 2026-12-20 — Servicio de usuario, foco de Hyprland y estado en directo

Se implementó `wacom-deckd` en Rust con lectura USB compartida, selección por clase activa, reconexión y publicación de estado mediante socket Unix. Se añadieron `status`, `watch` y la opción `--json`. Se instalaron los binarios, el perfil de Krita y la unidad de usuario. Quedó habilitada para el inicio gráfico sin alterar el script Python. Pasaron 24 pruebas. El arranque inmediato y la verificación de los sockets reales quedan pendientes en [INC-005](INCIDENCIAS.md#inc-005).

## 2026-12-20 — Confirmación de acceso y siguiente hito de Hyprland

Se cerró [INC-004](INCIDENCIAS.md#inc-004) tras la confirmación del usuario y la verificación de la regla instalada. Se propone integrar el foco de Hyprland y publicar el estado del perfil para el futuro panel. La consulta de ventana activa sigue pendiente en la sesión gráfica según [INC-002](INCIDENCIAS.md#inc-002).

## 2026-12-20 — Permisos del monitor para la sesión local

El usuario confirmó que la prueba física funcionó con sudo. Se preparó una regla udev para la interfaz USB 00 de la PTH-660 y se añadió una indicación al monitor ante permisos insuficientes. Se validaron la sintaxis y la selección de dispositivos mediante udevadm. Falta instalarla en el sistema y confirmar el funcionamiento sin sudo en [INC-004](INCIDENCIAS.md#inc-004).

## 2026-12-20 — Monitor USB, Touch Ring y contacto en las ExpressKeys

Se guardó la base en el commit `536b09e`. Se añadió el monitor USB de solo lectura, la conversión de posición del anillo y el mapa por contacto inmediato en cualquiera de los ocho botones. Los 500 ms corresponden únicamente a mantener pulsado el centro. La terminal permite simular contacto con `touch:3` y retirada con `leave:3`. Pasaron 18 pruebas, el formato y Clippy. Queda la comprobación física de [INC-003](INCIDENCIAS.md#inc-003).

## 2026-12-20 — Creación de los registros del proyecto

Se crearon el historial y el registro de incidencias. Se reconstruyeron las cinco peticiones anteriores a partir de la conversación y se añadieron enlaces desde el README.

## 2026-12-20 — Motor de perfiles y simulador de eventos

Se implementaron en Rust la selección y recarga de perfiles, los ocho botones, los cuatro modos del anillo y la memoria del modo por aplicación. Se añadieron los comandos `profiles`, `show` y `simulate`. Pasaron las 12 pruebas, el formato y Clippy. La lectura de TOML usa un adaptador temporal por [INC-001](INCIDENCIAS.md#inc-001). La lectura de eventos físicos sigue pendiente.

## 2026-12-20 — Creación del repositorio y detección de la tableta

Se inicializaron Git y el espacio de trabajo de Cargo con los paquetes de biblioteca y terminal. Se documentaron el alcance, la arquitectura, las pruebas y el perfil de Krita. El comando `devices` identificó la Intuos Pro M con identificador `056a:0357`. Pasaron las tres pruebas iniciales.

## 2026-12-20 — Elección de Rust y Quickshell

Se eligió Rust para el motor y la línea de comandos, TOML para los perfiles y Quickshell con QML para el futuro panel. Se propuso comunicar el servicio y la interfaz mediante un socket Unix.

## 2026-12-20 — Revisión de proyectos de la comunidad

Se revisaron Tablet, Plasma Wacom Center, Wacom Intuos Pro Scripts y Trazo. No se confirmó una solución que reuniera las funciones deseadas en Hyprland. Se conservaron como referencias para el diseño.

## 2026-12-20 — Alcance inicial para la Wacom Intuos Pro M

Se revisó el script de Krita existente y se identificaron ocho ExpressKeys y cuatro modos del Touch Ring. Se propuso mostrar el modo con una pulsación corta y consultar el mapa de botones con una pulsación larga. La consulta de dispositivos mediante Hyprland quedó pendiente de verificar en [INC-002](INCIDENCIAS.md#inc-002).
