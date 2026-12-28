#!/usr/bin/env bash
# Construye un paquete a partir de una revisión local, sin acceder a GitHub.
set -euo pipefail
cd "$(dirname "$0")/.."
rev=$(git rev-parse --verify "${1:-HEAD}^{commit}")
out=$PWD/target/dist
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
git show "$rev:packaging/PKGBUILD.in" > "$stage/PKGBUILD"
version=$(sed -n 's/^pkgver=//p' "$stage/PKGBUILD")
[[ $version =~ ^[0-9.a-z]+$ ]]
name=wacom-deck-$version
git archive --prefix="$name/" --format=tar "$rev" | gzip -n > "$stage/$name.tar.gz"
export SOURCE_DATE_EPOCH=$(git show -s --format=%ct "$rev")
cd "$stage"
# makepkg usa este archivo local en lugar de descargar el de la receta.
hash=$(sha256sum "$name.tar.gz")
sed -i "s/@SHA256@/${hash%% *}/" PKGBUILD
export PKGDEST=$stage SRCDEST=$stage BUILDDIR=$stage PACKAGER='Wacom Deck <build@wacom-deck.invalid>'
makepkg --clean --noconfirm --nosign
pkg=( "$name"-*.pkg.tar.zst )
[[ ${#pkg[@]} == 1 && -f $pkg ]]
pacman -Qip "$pkg" >/dev/null
mkdir extract
bsdtar -xf "$pkg" -C extract
bsdtar -xOf "$name.tar.gz" "$name/tests/package.sh" | bash -s -- "$stage/extract/usr"
sha256sum "$name.tar.gz" "$pkg" PKGBUILD > SHA256SUMS
sha256sum "$name.tar.gz" PKGBUILD > SHA256SUMS.public
mkdir -p "$out"
install -m644 "$name.tar.gz" "$pkg" PKGBUILD SHA256SUMS SHA256SUMS.public "$out/"
echo "Entrega en $out"
