# Primera versión de Wacom Deck

[English](en/01-scope.md)

La persona que dibuja debe poder responder dos preguntas sin salir del lienzo. ¿Qué hará el siguiente giro del anillo? ¿Qué función tiene cada botón en la aplicación activa?

## Flujo previsto en Krita

1. Al entrar en Krita se activa su perfil. El primer modo es Tamaño de pincel. El mapa permite consultar el modo actual sin cambiarlo.
2. Una pulsación breve del centro avanza un modo al soltar. Tras Capas vuelve a Tamaño de pincel.
3. Mantener un dedo un segundo en la misma ExpressKey muestra el mapa. Un contacto más breve se cancela. Los atajos se ejecutan al pulsar sin esperar ese segundo. Retirar el último dedo lo oculta. La pulsación larga del centro (500 ms en Krita) sigue disponible como alternativa por USB.
4. Mientras se muestra el mapa, se resaltan los botones en contacto. Solo la pulsación activa el atajo. Girar el anillo no genera una notificación por cada paso.
5. Al cambiar de ventana se cierran los avisos pendientes. Cada perfil conserva su modo durante la sesión. Fuera de aplicaciones configuradas se suspenden los atajos del pad.

Ejemplo del aviso de 1,5 segundos al pasar al segundo modo en la simulación

![Modo Zoom en la vista previa del Touch Ring](touch-ring.png)

La cifra 2/4 identifica la función seleccionada. La posición del dedo en la circunferencia sirve para calcular el giro. El programa tampoco conoce el porcentaje de zoom del lienzo.

## Mapa de referencia

Las asignaciones proceden del script local `~/.local/bin/wacom-pad-krita`. La interfaz mostrará lo configurado en el [perfil](krita.toml). Si alguien cambia un atajo dentro de Krita deberá actualizar el perfil para que coincidan.

| Posición de arriba abajo | Función | Atajo |
| --- | --- | --- |
| 1 | Deshacer | Ctrl + Z |
| 2 | Rehacer | Ctrl + Mayús + Z |
| 3 | Borrador | E |
| 4 | Pincel | B |
| Centro | Cambiar modo o consultar el mapa | Pulsación breve o larga |
| 5 | Tamaño al arrastrar | Mayús |
| 6 | Cuentagotas | Ctrl |
| 7 | Línea recta | V |
| 8 | Desplazar | Espacio |

| Modo | Horario | Antihorario | Posiciones por paso |
| --- | --- | --- | --- |
| Tamaño de pincel | ] | [ | 3 |
| Zoom | = | - | 6 |
| Rotar lienzo | 6 | 4 | 6 |
| Capas | Re Pág | Av Pág | 9 |

## Criterios de aceptación

- El panel aparece sobre el lienzo sin cambiar la ventana activa ni interceptar el lápiz. Un nuevo aviso sustituye al anterior.
- El modo mostrado coincide con la acción del siguiente giro, incluso tras volver de otra aplicación.
- Los ocho botones respetan la duración de la pulsación. Cambiar de aplicación con Ctrl pulsado libera Ctrl.
- Desconectar la tableta oculta el mapa. Al reconectar, el servicio vuelve a encontrar el pad aunque cambie su número de evento.
- Una aplicación sin perfil no hereda los atajos de Krita.

El [editor gráfico](05-editor.md) está en pruebas. La batería se muestra [por Bluetooth](07-bluetooth.md). El [menú radial](09-menu-radial.md) funciona en la PTH-660. La [publicación en AUR](10-aur.md) está preparada.
