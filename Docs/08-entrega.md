# Fase 8 · Wacom Deck 1.0.0-rc.1

Esta candidata permite probar la recuperación tras suspensión y ampliar la validación a otras tabletas. La PTH-660 USB es el modelo de referencia. Los demás lectores siguen en pruebas. La versión requiere Linux, Hyprland y Quickshell. En Arch se incluye una receta para x86_64.

## Instalación limpia

Elige una vía. Una instalación anterior en `~/.local` y las unidades del directorio de usuario pueden tener prioridad sobre una instalación del sistema. Para actualizar esa instalación usa el [instalador de usuario](../README.md#servicio-de-usuario).

### Paquete local

Desde la carpeta `target/dist` de la compilación local ejecuta lo siguiente.

```bash
sha256sum -c SHA256SUMS
sudo pacman -U ./wacom-deck-1.0.0rc1-1-x86_64.pkg.tar.zst
```

### Compilación con la receta de la entrega

Coloca el archivo fuente `wacom-deck-1.0.0rc1.tar.gz`, `PKGBUILD` y `SHA256SUMS.public` en la misma carpeta. Con las herramientas de base-devel instaladas, revisa la receta y compila sin sudo.

```bash
sha256sum -c SHA256SUMS.public
makepkg -si
```

### Puesta en marcha del paquete

Reconecta la tableta para aplicar los permisos udev. Una regla antigua con el mismo nombre en `/etc/udev/rules.d` tiene prioridad sobre la del paquete. Comprueba los perfiles y arranca los servicios desde la sesión de Hyprland.

```bash
wacom-deck init
wacom-deck devices
systemctl --user daemon-reload
systemctl --user enable --now wacom-deck.service wacom-deck-panel.service
wacom-deck status
wacom-deck edit
```

`init` conserva ajustes existentes y solo añade el perfil de Krita si la carpeta de perfiles está vacía. Una instalación limpia empieza en observación. Puedes consultar el mapa sin configurar un emisor de atajos.

Si no usas el emisor anterior y ya tienes permiso de sesión sobre `/dev/uinput`, comprueba que ningún otro programa emita los mismos atajos. Para habilitar la salida nativa crea el archivo vacío `${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/native` y reinicia `wacom-deck.service`. Elimina el marcador y reinicia para volver a observación. Los modelos experimentales también requieren la [autorización por modelo](06-modelos.md). Si usas el antiguo script Python sigue la [migración](../README.md#emisor-de-atajos-de-la-pth-660).

## Verificación y reversión

1. Ejecuta `wacom-deck preview` y `wacom-deck preview --ring` con el perfil de Krita.
2. Cambia entre Krita y otra aplicación. Comprueba el mapa, el lápiz y la desconexión del pad, también con un botón pulsado.
3. Sigue la [prueba de suspensión](INCIDENCIAS.md#inc-016) sin cerrar Krita. En el siguiente inicio revisa [INC-017](INCIDENCIAS.md#inc-017).
4. Antes de desinstalar, deshaz en el editor los ajustes de Krita que quieras revertir. Para retirar el paquete usa `systemctl --user disable --now wacom-deck-panel.service wacom-deck.service` y `sudo pacman -R wacom-deck`. Se conservan los perfiles.

## Preparar una entrega

Desde un clon Git, `./packaging/release.sh` compila HEAD en un directorio temporal con makepkg y Cargo sin descargas. También acepta una revisión. Genera el archivo fuente, la receta con la suma SHA-256, el paquete y el manifiesto en `target/dist/`. Comprueba los binarios y las rutas de los paneles en una instalación extraída. El archivo `packaging/PKGBUILD.in` es la plantilla de la receta.

## Publicar la candidata

El código de [1.0.0-rc.1](https://github.com/Stevenjsg/wacom-deck/tree/a772302efb6eb088428bcf710808d2159c29382a) ya está en el historial público. Puedes compilarlo desde un clon con `./packaging/release.sh a772302efb6e`.

Para crear la versión preliminar desde el repositorio de trabajo original se necesitan la rama local `public`, la etiqueta local `v1.0.0-rc.1`, los archivos de `target/dist/` generados desde esa etiqueta y una sesión de gh autenticada con acceso de escritura. Si necesitas regenerar esos archivos, usa `./packaging/release.sh v1.0.0-rc.1` en ese repositorio.

```bash
./packaging/publish.sh Stevenjsg/wacom-deck a772302efb6e
```

El segundo argumento identifica la revisión de GitHub que se va a etiquetar. El script comprueba la cuenta, la visibilidad, el correo de privacidad del historial local y las sumas. Verifica que la revisión pertenezca a main y que su árbol coincida exactamente con la candidata. Así se conservan los commits posteriores de documentación y mantenimiento. Los identificadores de los commits locales y públicos son distintos porque el historial público conserva el commit inicial de GitHub.

La versión preliminar distribuye el código y la receta verificable. El binario creado en el equipo de desarrollo se reserva para uso local porque sus metadatos de Arch incluyen el inventario de paquetes de ese equipo.
