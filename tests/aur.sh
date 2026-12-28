#!/usr/bin/env bash
# Simular AUR en un repositorio temporal, sin red ni credenciales.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config GIT_CONFIG_NOSYSTEM=1 PATH="$tmp:$PATH"
export GIT_CONFIG_GLOBAL=$tmp/gitconfig REAL_MAKEPKG
REAL_MAKEPKG=$(command -v makepkg)
mkdir -p "$tmp/work/packaging" "$tmp/work/crates/cli" "$tmp/work/target/dist"
cp packaging/aur.sh "$tmp/work/packaging/"
cp crates/cli/Cargo.toml "$tmp/work/crates/cli/"
sed 's/@SHA256@/0000000000000000000000000000000000000000000000000000000000000000/' \
    packaging/PKGBUILD.in > "$tmp/work/target/dist/PKGBUILD"
cat > "$tmp/gh" <<'STUB'
#!/usr/bin/env bash
echo 1+Test@users.noreply.github.com
STUB
# La descarga se simula. .SRCINFO procede del makepkg real.
cat > "$tmp/makepkg" <<'STUB'
#!/usr/bin/env bash
if [[ $1 == --verifysource ]]; then [[ ! -e $HOME/sin-fuente ]]; else exec "$REAL_MAKEPKG" "$@"; fi
STUB
chmod +x "$tmp/gh" "$tmp/makepkg"
git config --global user.name Test
git config --global user.email personal@example.com
git config --global init.defaultBranch master
git config --global protocol.allow never
git config --global protocol.file.allow always
git config --global "url.file://$tmp/aur.git.insteadOf" ssh://aur@aur.archlinux.org/wacom-deck.git
git init -q --bare "$tmp/aur.git"
remote() { git --git-dir="$tmp/aur.git" "$@"; }
cd "$tmp/work"
git init -q && git add packaging crates && git commit -qm Inicio
version=$(sed -n 's/^pkgver=//p' target/dist/PKGBUILD)
tag=v$(sed -n 's/^version = "\(.*\)"$/\1/p' crates/cli/Cargo.toml)
# Sin --push no se modifica AUR.
bash packaging/aur.sh >/dev/null
[[ -z $(remote for-each-ref) ]]
grep -Fxq $'\tpkgver = '"$version" target/aur/.SRCINFO
grep -Fxq $'\tlicense = GPL-3.0-or-later' target/aur/.SRCINFO
grep -Fq "/releases/download/$tag/wacom-deck-$version.tar.gz" target/aur/.SRCINFO
bash packaging/aur.sh --push >/dev/null 2>&1
[[ $(remote ls-tree --name-only master) == $'.SRCINFO\nPKGBUILD' ]]
[[ $(remote log --format='%ae %ce' master) == '1+Test@users.noreply.github.com 1+Test@users.noreply.github.com' ]]
before=$(remote rev-parse master)
# Repetir no crea otro commit. Una revisión de la receta sí.
bash packaging/aur.sh --push 2>/dev/null | grep -q 'ya tiene'
[[ $(remote rev-parse master) == "$before" ]]
sed -i 's/^pkgrel=1/pkgrel=2/' target/dist/PKGBUILD
bash packaging/aur.sh --push >/dev/null 2>&1
[[ $(remote rev-parse master~1) == "$before" ]]
# Un archivo público que falta o no coincide, u otra versión, impiden subir.
before=$(remote rev-parse master)
sed -i 's/^pkgrel=2/pkgrel=3/' target/dist/PKGBUILD
touch "$tmp/sin-fuente"
if bash packaging/aur.sh --push >/dev/null 2>&1; then exit 1; fi
rm "$tmp/sin-fuente"
sed -i 's/^pkgver=.*/pkgver=0.0.1/' target/dist/PKGBUILD
if bash packaging/aur.sh --push >/dev/null 2>&1; then exit 1; fi
[[ $(remote rev-parse master) == "$before" ]]
echo "AUR simulado: preparación, subida, correo privado y rechazos."
