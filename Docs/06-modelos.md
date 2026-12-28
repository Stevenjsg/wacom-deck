# Compatibilidad con varias tabletas

[English](en/06-models.md)

## Fase 6 · 2026-12-27

El servicio selecciona un pad a la vez. Al desconectarlo, libera las teclas y vuelve a buscar. Solo la PTH-660 USB se ha probado físicamente. El resto del catálogo es experimental y arranca en modo de lectura incluso si está activa la salida nativa.

| Modelo USB | Entrada prevista | Lector | Lápiz en el panel |
| --- | --- | --- | --- |
| PTH-660 | 8 teclas, anillo con 4 modos y contacto capacitivo | hidraw | Sí |
| PTH-860 | Misma distribución, límites del lápiz propios | hidraw | Experimental |
| PTH-460 | 6 teclas y un anillo de un modo | evdev | Sin monitor |
| PTK670 | 8 teclas y dos diales de 3 modos | evdev | Sin monitor |
| CTL-4100 | 4 teclas sin anillo | evdev | Sin monitor |

El lápiz sigue funcionando bajo el controlador del sistema. Solo se sincronizan los LED en la PTH-660 USB. En evdev, la pulsación muestra el mapa. Comprueba los códigos y sentidos de giro reales con `wacom-deck watch` antes de habilitar los atajos. Actualiza la [regla de acceso](../README.es.md#permisos-usb) para los nuevos dispositivos.

```bash
wacom-deck devices
wacom-deck devices --models
wacom-deck devices --catalog
WACOM_DECK_MODEL=CTL-4100 wacom-deck preview
WACOM_DECK_MODEL=PTK670 wacom-deck simulate krita Docs/krita.toml dial2:1 dial1:center
```

Debajo de cada tableta conectada, `wacom-deck devices` compara los controles que declara Linux con los del catálogo. No necesita permisos. El centro de cada anillo o dial cuenta como botón, así que una PTK670 muestra 10 botones y dos diales. Si algo no coincide, no actives los atajos y copia el resultado en una [incidencia de GitHub](https://github.com/Stevenjsg/wacom-deck/issues). Si coincide, falta comprobar el sentido de giro y cada tecla con `wacom-deck watch`. La lista de la PTK670 y la CTL-4100 se ha contrastado con [capturas de tabletas reales](https://github.com/linuxwacom/wacom-hid-descriptors) de la comunidad linuxwacom.

En el editor elige una tableta y asigna las acciones del perfil a sus controles. El selector edita la distribución, sin forzar al servicio a cambiar de tableta. Se conservan las acciones sin equivalente. El perfil clásico mantiene sus ocho teclas y cuatro modos. Con `format = 2` en la raíz del TOML se admiten entre una y ocho teclas consecutivas y hasta dieciséis modos, incluido un perfil sin anillo. Los índices empiezan en uno. Ejemplo para un perfil clásico con una asignación parcial de botones y otra de diales en dos modelos diferentes.

```toml
[devices.CTL-4100]
keys = [8, 3]

[devices.PTK670]
dial1 = [1, 2, 3]
dial2 = [4, 3, 2]
```

Para autorizar el modelo solo después de comprobarlo, crea por ejemplo `touch "${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/enable-PTH-860-usb"` y reinicia `wacom-deck.service`. Elimina ese archivo y reinicia para volver a solo lectura. Comprueba que no hay otro gestor de atajos activo.

## Diseño inicial

Propuesta del 23 de diciembre de 2026. La única combinación validada con hardware es la Intuos Pro M PTH-660 por USB. El objetivo inicial es que la misma instalación se adapte a la tableta conectada, manteniendo el editor y los perfiles actuales.

## Qué necesita saber el programa

Al cambiar a una tableta con menos botones, el usuario debería poder abrir Krita y reutilizar las acciones que ya configuró. El editor mostraría los controles disponibles y avisaría de las funciones sin asignar. Volver a conectar la PTH-660 recuperaría todas sus asignaciones, sin reconstruir el perfil.

| Capa | Responsabilidad | Ejemplo |
| --- | --- | --- |
| Modelo y conexión | Identificar el dispositivo y describir sus controles físicos | Ocho teclas, un anillo con centro y cuatro modos |
| Lectura | Convertir los informes del controlador en eventos comunes | Contacto en la tecla 2, pulsación, liberación, giro o fin de giro |
| Perfil de aplicación | Guardar acciones, nombres, atajos y tiempos | Deshacer en Krita, con un atajo y el tiempo de contacto heredado |
| Asignación por modelo | Relacionar cada control físico con una acción | Una función del anillo pasa al segundo dial en otra tableta |
| Presentación | Dibujar el modelo seleccionado y omitir funciones ausentes | Sin dibujo de anillo si solo hay teclas |

La integración con Krita, la selección de aplicación de Hyprland y el teclado virtual pueden seguir compartidos. La curva de Krita es global dentro de esa aplicación. No se debe aplicar automáticamente otra curva al cambiar de tableta.

## Dos fuentes de información

- Usar [libwacom](https://github.com/linuxwacom/libwacom) para consultar el modelo, la distribución y los controles descritos. Comparar esos datos con las capacidades observadas en Linux. Una ficha de catálogo por sí sola no acredita compatibilidad.
- Evaluar [libinput](https://wayland.freedesktop.org/libinput/doc/latest/tablet-support.html) o evdev para leer botones, anillos y lápiz cuando el controlador ya los expone. Mantener el lector hidraw de la PTH-660 para el contacto sin pulsar. Usar una única fuente para cada evento físico y evitar atajos duplicados. Si falta el contacto capacitivo, ofrecer una consulta explícita del mapa sin modificar la pulsación normal.

### Modelos para validar la propuesta

| Dispositivo | Controles según las fichas locales de libwacom 2.20.1 | Qué demuestra |
| --- | --- | --- |
| PTH-660 USB | Ocho ExpressKeys, anillo, centro y cuatro modos | Referencia física y compatibilidad con los TOML actuales |
| [PTH-860](https://github.com/linuxwacom/libwacom/blob/master/data/wacom-intuos-pro-2-l.tablet) USB | Misma disposición del pad, superficie mayor | Separar los límites del lápiz y el identificador USB de la lógica del pad |
| PTH-460 USB | Siete botones contando el central, anillo sin selector de modos declarado | El centro no siempre cambia de modo. La consulta del mapa y el LED son opcionales |
| [PTK670](https://github.com/linuxwacom/libwacom/blob/master/data/wacom-intuos-pro-3-m.tablet) USB | Dos diales con tres modos cada uno | El modo y el giro acumulado pertenecen a cada dial |
| PTH-660 Bluetooth | El mismo modelo se anuncia con otro identificador | Reconocer el producto y decodificar sus informes son pasos distintos |

Comprobar el catálogo local con `libwacom-list-devices`. Las fichas de referencia son `wacom-intuos-pro-2-{s,m,l}.tablet` y `wacom-intuos-pro-3-m.tablet` en `/usr/share/libwacom/`. El atributo de tacto de la superficie no demuestra que se detecte el dedo apoyado en una ExpressKey.

## Orden de trabajo propuesto

1. **Estabilizar la recuperación.** Resolver [INC-016](INCIDENCIAS.md#inc-016) y separar el arranque gráfico de [INC-017](INCIDENCIAS.md#inc-017). Al recuperar la sesión, descartar gestos pendientes, comprobar el pad y el foco y reenviar el estado al panel. Probar también el desbloqueo con Krita ya enfocada.
2. **Extraer la descripción de la PTH-660 sin cambiar su comportamiento.** Centralizar identificación y conexión en lugar de repartirlas entre `lib.rs`, `usb.rs`, reglas udev y el editor. Ampliar `wacom-deck devices` para distinguir modelo reconocido, lector compatible y capacidades verificadas. No ampliar permisos USB a todos los dispositivos del fabricante.
3. **Separar el formato de los informes del motor.** Mantener las máscaras de ocho bits, las 72 posiciones y los límites del lápiz dentro del lector concreto. El motor recibirá eventos con identificador de control, dirección y unidades normalizadas. Distinguir posición absoluta de un anillo y pasos relativos de un dial. Conservar el estado independiente por dispositivo y control.
4. **Adaptar el editor y el protocolo.** Sustituir tamaños fijos en `profiles.rs`, `decode.py`, `engine.rs`, `Feed.qml`, `Deck.qml` y `EditorView.qml`. Hacer que el panel reciba la descripción junto con el estado. Leer los perfiles actuales como ocho teclas y un anillo. La migración debe preservar comentarios, copias, herencia de tiempos y asignaciones sin equivalente. Probar que una interfaz anterior puede seguir mostrando la PTH-660 durante la transición.
5. **Verificar otro modelo.** Empezar por la PTH-860 USB en modo de solo lectura y comparar eventos reales con los simulados. Añadir pruebas sintéticas para un modelo sin anillo y para dos diales independientes. Activar la emisión de atajos solo tras comprobar una acción por gesto. Tratar Bluetooth y el uso de dos tabletas simultáneas como pruebas independientes.

Para declarar compatible una combinación de modelo y conexión hay que probar pulsación y liberación, funcionamiento de cada control anunciado, cambio de foco, desconexión durante una pulsación y reanudación. Publicar por separado las capacidades que no se hayan podido verificar, como el contacto sin pulsar o la escritura de LED. La simulación permite probar el editor sin disponer de cada tableta.
