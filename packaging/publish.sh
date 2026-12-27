#!/usr/bin/env bash
# Publica solo la etiqueta revisada. No hereda los remotos del directorio.
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${1:?Indica usuario/wacom-deck}
tag=v1.0.0-rc.1
ref=refs/tags/$tag
[[ $repo =~ ^[A-Za-z0-9-]+/wacom-deck$ ]]
rev=$(git rev-parse --verify "$ref^{commit}")
git merge-base --is-ancestor "$rev" public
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
[[ $(gh repo view "$repo" --json visibility --jq .visibility) == PUBLIC ]]
url="https://github.com/$repo.git"
github_git() {
    git -c credential.helper= -c 'credential.helper=!gh auth git-credential' "$@"
}
github_git fetch --no-tags "$url" refs/heads/main
head=$(git rev-parse FETCH_HEAD)
# main puede haber avanzado desde la entrega. Con una revisión explícita,
# solo se etiqueta el commit publicado si su contenido coincide byte a byte.
published=${2:-}
if [[ -n "$published" ]]; then
    [[ $published =~ ^[0-9a-f]{7,40}$ ]]
    candidate=$(git rev-parse --verify "$published^{commit}")
    if ! git merge-base --is-ancestor "$candidate" "$head" ||
       ! git diff --quiet "$candidate" "$rev"; then
        echo 'La revisión indicada no pertenece a main o difiere de la entrega.' >&2
        exit 1
    fi
    github_git push "$url" "$candidate:$ref"
elif ! git diff --quiet "$head" "$rev"; then
    # Solo se une automáticamente una rama inicial que contenga el mismo .gitignore.
    if [[ $(git ls-tree -r --name-only "$head") != .gitignore ]] ||
       ! git diff --quiet "$head" "$rev" -- .gitignore; then
        echo 'main contiene cambios adicionales. Revisa las diferencias antes de publicar.' >&2
        exit 1
    fi
    head=$(git -c user.email="$emails" -c user.name="$owner" commit-tree "$rev^{tree}" \
        -p "$head" -p "$rev" -m 'Integra las fases de Wacom Deck en main')
    github_git push --atomic "$url" "$head:refs/heads/main" "$head:$ref"
else
    github_git push "$url" "$head:$ref"
fi
# .BUILDINFO del paquete local enumera los paquetes del equipo de compilación.
# La entrega pública solo incluye el código y la receta con suma verificada.
cd "$dir"
sha256sum -c SHA256SUMS.public
gh release create "$tag" --repo "$repo" --verify-tag --prerelease --title "Wacom Deck $tag" \
    --notes 'PTH-660 USB como referencia. Compatibilidad experimental con otros modelos y Bluetooth. Consulta Docs/08-entrega.md para instalar y probar.' \
    "$src" PKGBUILD SHA256SUMS.public
