#!/usr/bin/env bash
# Publica solo la etiqueta revisada. No hereda los remotos del directorio.
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${1:?Indica usuario/wacom-deck}
tag=v1.0.0-rc.1
ref=refs/tags/$tag
[[ $repo =~ ^[A-Za-z0-9-]+/wacom-deck$ ]]
rev=$(git rev-parse --verify "$ref^{commit}")
[[ $(git rev-parse public) == "$rev" ]]
# Evitar publicar el correo de los commits de trabajo.
emails=$(git log --format='%ae%n%ce' "$rev" | sort -u)
[[ $emails =~ ^[A-Za-z0-9+-]+@users\.noreply\.github\.com$ ]] || {
    echo 'La revisión contiene una dirección sin anonimizar.' >&2
    exit 1
}
dir=$PWD/target/dist
src=wacom-deck-1.0.0rc1.tar.gz
expected=$(git archive --prefix=wacom-deck-1.0.0rc1/ --format=tar "$rev" | gzip -n | sha256sum)
[[ ${expected%% *} == "$(sha256sum "$dir/$src" | cut -d' ' -f1)" ]]
(cd "$dir" && sha256sum -c SHA256SUMS)
export GH_HOST=github.com
owner=$(gh api user --jq .login)
[[ $repo == "$owner/wacom-deck" ]]
if ! gh repo view "$repo" --json visibility >/dev/null 2>&1; then
    gh repo create "$repo" --public --description 'Perfiles, mapas de ExpressKeys y avisos para tabletas Wacom en Hyprland'
fi
[[ $(gh repo view "$repo" --json visibility --jq .visibility) == PUBLIC ]]
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' \
    push --atomic "https://github.com/$repo.git" "$rev:refs/heads/main" "$ref:$ref"
# .BUILDINFO del paquete local enumera los paquetes del equipo de compilación.
# La entrega pública solo incluye el código y la receta con suma verificada.
cd "$dir"
sha256sum -c SHA256SUMS.public
gh release create "$tag" --repo "$repo" --verify-tag --prerelease --title "Wacom Deck $tag" \
    --notes 'PTH-660 USB como referencia. Compatibilidad experimental con otros modelos y Bluetooth. Consulta Docs/08-entrega.md para instalar y probar.' \
    "$src" PKGBUILD SHA256SUMS.public
