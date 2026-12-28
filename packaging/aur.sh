#!/usr/bin/env bash
# Prepara el repositorio de AUR a partir de la versión publicada en GitHub.
# Solo sube los cambios con --push.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( $# > 1 )) || [[ -n ${1:-} && $1 != --push ]]; then
    echo "Uso: $0 [--push]" >&2
    exit 2
fi
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' crates/cli/Cargo.toml)
recipe=$PWD/target/dist/PKGBUILD
out=$PWD/target/aur
[[ -f $recipe ]] || { echo "Falta la receta. Ejecuta ./packaging/release.sh v$version" >&2; exit 1; }
grep -Fxq "pkgver=${version/-rc./rc}" "$recipe" || {
    echo "La receta de target/dist no corresponde a $version." >&2
    exit 1
}
if grep -q '@SHA256@' "$recipe"; then
    echo "La receta no tiene la suma del archivo fuente." >&2
    exit 1
fi
mkdir -p "$out"
install -m644 "$recipe" "$out/PKGBUILD"
# Descargar el archivo público en una carpeta vacía y compararlo con la suma.
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
mkdir "$stage/src"
(
    cd "$out"
    SRCDEST=$stage/src BUILDDIR=$stage makepkg --verifysource --nodeps --noconfirm
    makepkg --printsrcinfo > .SRCINFO
)
if [[ ${1:-} != --push ]]; then
    echo "Receta de AUR en $out. Para subirla: $0 --push"
    exit 0
fi
name=$(git log -1 --format=%an)
email=$(GH_HOST=github.com gh api user --jq '"\(.id)+\(.login)@users.noreply.github.com"')
[[ $email =~ ^[0-9]+\+[A-Za-z0-9-]+@users\.noreply\.github\.com$ ]]
git clone -q ssh://aur@aur.archlinux.org/wacom-deck.git "$stage/aur"
cd "$stage/aur"
install -m644 "$out/PKGBUILD" "$out/.SRCINFO" .
git add PKGBUILD .SRCINFO
if git diff --cached --quiet; then
    echo "AUR ya tiene esta receta."
    exit 0
fi
GIT_AUTHOR_NAME=$name GIT_AUTHOR_EMAIL=$email GIT_COMMITTER_NAME=$name GIT_COMMITTER_EMAIL=$email \
    git -c commit.gpgsign=false commit -qm "wacom-deck ${version/-rc./rc}"
# AUR solo admite la rama master.
git push -q origin HEAD:refs/heads/master
echo "Publicado en https://aur.archlinux.org/packages/wacom-deck"
