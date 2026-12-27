# Fase 9 · Menú radial

Una ExpressKey puede abrir un menú con entre dos y ocho acciones. Cada perfil tiene el suyo y ninguno viene activado de fábrica.

![Configuración del menú radial de un perfil](editor-menu.png)

## Uso

1. Mantén pulsada la tecla del menú. Aparece en el lateral izquierdo del monitor activo, sin quitar el foco a la aplicación.
2. Desliza el dedo por el Touch Ring. El sector sigue la posición del dedo: el primero está arriba y los demás continúan en sentido horario. En los modelos con diales, cada paso avanza un sector.
3. Suelta la tecla. El atajo del sector elegido se ejecuta una vez. Puedes levantar antes el dedo del anillo sin perder la elección.

Para cancelar, pulsa el centro del anillo o suelta la tecla antes de elegir. Cambiar de aplicación, perder la conexión o recargar el perfil también cancela. Mientras el menú está abierto, el anillo no envía sus atajos y el centro no cambia de modo.

Con la salida en modo de observación el menú se muestra, pero no se envían teclas.

## Configuración

En `wacom-deck edit`, abre **Menú radial**, elige la tecla y el número de sectores y escribe el nombre y el atajo de cada uno. El menú nuevo empieza con una copia de tus primeras cuatro acciones. **Sin menú** lo retira y la tecla recupera su atajo anterior.

En el archivo del perfil ocupa estas secciones:

```toml
[menu]
button = 8

[menu.items.1]
name = "Guardar"
keys = ["KEY_LEFTCTRL", "KEY_S"]

[menu.items.2]
name = "Espejo"
keys = ["KEY_M"]
```

`button` es el número de la acción en `[buttons]`. Si un modelo tiene las teclas reasignadas en `[devices]`, el menú acompaña a la acción. Los sectores se numeran sin saltos.

La CTL-4100 no tiene anillo ni diales. En ese modelo el menú se ignora y la tecla conserva su atajo.

Las versiones hasta la 1.0.0-rc.2 rechazan un perfil con `[menu]`. Retira el menú antes de volver a una de ellas.

## Comprobación

```bash
wacom-deck preview --menu
wacom-deck simulate krita ~/.config/wacom-deck/profiles +8 18 42 -8
```

La vista previa recorre los sectores del perfil instalado sin tableta ni teclas. La simulación abre el menú con la tecla 8, pasa por la posición superior y por la 42 y suelta.

Hay pruebas del motor en `crates/core/tests/menu.rs`, del panel en `tests/qml/tst_radial.qml` y del guardado en `tests/editor.sh`. **Falta la prueba con la tableta**, por USB y por Bluetooth:

- El sector resaltado coincide con la posición del dedo.
- El atajo se ejecuta una sola vez en Krita al soltar.
- El centro cancela sin cambiar de modo.
- Se puede dibujar justo después de cerrar el menú.
