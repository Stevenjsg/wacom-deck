# Fase 10 · Publicación en AUR

[English](en/10-aur.md)

El paquete se llama `wacom-deck` y compila la versión publicada en [GitHub Releases](https://github.com/Stevenjsg/wacom-deck/releases). La receta de AUR es la misma que acompaña a cada versión. El 28 de diciembre de 2026 el nombre estaba libre.

## Preparar

Con la versión ya [publicada en GitHub](08-entrega.md#publicar-una-versión):

```bash
./packaging/aur.sh
```

El script comprueba que la receta corresponde a la versión del proyecto, descarga el archivo público en una carpeta vacía, verifica la suma y deja `PKGBUILD` y `.SRCINFO` en `target/aur/`. No sube nada.

## Cuenta y clave

Solo hace falta una vez.

1. Crea la cuenta en [aur.archlinux.org/register](https://aur.archlinux.org/register). El nombre de usuario es público.
2. Crea una clave exclusiva para AUR y ponle una contraseña.

   ```bash
   ssh-keygen -t ed25519 -f ~/.ssh/aur -C aur
   ```

3. Añade estas líneas a `~/.ssh/config`.

   ```
   Host aur.archlinux.org
       IdentityFile ~/.ssh/aur
       User aur
   ```

4. Copia el contenido de `~/.ssh/aur.pub` en el campo de clave pública SSH de tu cuenta. El archivo `~/.ssh/aur`, sin extensión, es privado y no se comparte.
5. Ejecuta `ssh aur@aur.archlinux.org help`. La primera vez, compara la huella que aparece con las que publica la portada de AUR antes de aceptarla.

## Subir

```bash
./packaging/aur.sh --push
```

El commit usa la dirección privada de GitHub, porque el historial de AUR es público. Si la receta no ha cambiado, no se sube nada.

## Mantener

Con cada versión nueva, publícala en GitHub y repite la subida. Si solo cambia la receta, aumenta `pkgrel`. Revisa los comentarios y avisos de la página del paquete.

`bash tests/aur.sh` simula la preparación, la subida y los rechazos en un repositorio temporal.
