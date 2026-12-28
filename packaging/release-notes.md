# Wacom Deck 1.0.0-rc.3

Añade el menú radial y evita una de las desconexiones por Bluetooth de la Intuos Pro M (PTH-660).

- **Menú radial.** Mantén una ExpressKey, elige con el anillo entre dos y ocho acciones y suelta para ejecutarla. Se configura por perfil en `wacom-deck edit`. Consulta `Docs/09-menu-radial.md`.
- **Aviso para soltar el centro.** Mantener el centro del anillo unos tres segundos desconecta la PTH-660 por Bluetooth. Ese gesto ya no abre el mapa por Bluetooth y muestra un aviso antes del corte. Por USB no cambia.
- **Licencia.** El proyecto se distribuye bajo GPL-3.0-or-later.
- **Receta de Arch.** `PKGBUILD` descarga el código de esta versión y sirve para AUR.

## Al actualizar

Los perfiles y ajustes anteriores siguen siendo válidos. Un perfil con menú radial no funciona en la rc.2 ni en versiones anteriores.

## Pendiente

Por Bluetooth, la PTH-660 se apaga unos 17 segundos después de conectar si no se usa. Acerca el lápiz en cuanto conecte. La PTH-860 y los demás modelos siguen sin probarse con una tableta real. Consulta `Docs/08-entrega.md` para instalar y comprobar la versión.
