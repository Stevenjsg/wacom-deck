#!/usr/bin/env bash
# Simular AUR en un repositorio temporal, sin red ni credenciales.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config GIT_CONFIG_NOSYSTEM=1 PATH="$tmp:$PATH"
export GH_HOST=otro.example.com TMPDIR=$tmp/temporal
mkdir "$TMPDIR"
export GIT_CONFIG_GLOBAL=$tmp/gitconfig REAL_MAKEPKG
REAL_MAKEPKG=$(command -v makepkg)
mkdir -p "$tmp/work/packaging" "$tmp/work/crates/cli" "$tmp/work/target/dist"
cp packaging/aur.sh "$tmp/work/packaging/"
cp crates/cli/Cargo.toml "$tmp/work/crates/cli/"
sed 's/@SHA256@/0000000000000000000000000000000000000000000000000000000000000000/' \
    packaging/PKGBUILD.in > "$tmp/work/target/dist/PKGBUILD"
cat > "$tmp/gh" <<'STUB'
#!/usr/bin/env bash
[[ $GH_HOST == github.com ]] && echo "${EMAIL-1+Test@users.noreply.github.com}"
STUB
# La descarga se simula. .SRCINFO procede del makepkg real.
cat > "$tmp/makepkg" <<'STUB'
#!/usr/bin/env bash
if [[ $1 == --verifysource ]]; then
    # La descarga debe empezar en una carpeta vacía para no reutilizar otra copia.
    [[ -d $SRCDEST && -z $(ls -A "$SRCDEST") && ! -e $HOME/sin-fuente ]]
else exec "$REAL_MAKEPKG" "$@"; fi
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
(cd / && bash "$tmp/work/packaging/aur.sh") | grep 'Para subirla' >/dev/null
[[ -z $(remote for-each-ref) ]]
# Cada rechazo parte de una receta que se podría subir.
rejected() {
    local before code=0
    before=$(remote for-each-ref)
    "$@" >"$tmp/log" 2>&1 || code=$?
    (( code )) || { echo "Se subió: $*" >&2; exit 1; }
    [[ $(remote for-each-ref) == "$before" ]] || { echo "Cambió AUR: $*" >&2; exit 1; }
    return 0
}
push() { bash packaging/aur.sh --push; }
rejected bash packaging/aur.sh --psuh
grep -q '^Uso: ' "$tmp/log"
rejected bash packaging/aur.sh --push otro
for address in personal@example.com null+null@users.noreply.github.com '1+Test@users.noreply.github.com.example.com' ''; do
    EMAIL=$address rejected push
done
cp target/dist/PKGBUILD "$tmp/receta"
rm target/dist/PKGBUILD
rejected push
grep -q 'Falta la receta' "$tmp/log"
sed 's/^sha256sums=.*/sha256sums=(@SHA256@)/' "$tmp/receta" > target/dist/PKGBUILD
rejected push
grep -q 'no tiene la suma' "$tmp/log"
cp "$tmp/receta" target/dist/PKGBUILD
grep -Fxq $'\tpkgver = '"$version" target/aur/.SRCINFO
grep -Fxq $'\tlicense = GPL-3.0-or-later' target/aur/.SRCINFO
grep -Fq "/releases/download/$tag/wacom-deck-$version.tar.gz" target/aur/.SRCINFO
bash packaging/aur.sh --push >/dev/null 2>&1
[[ $(remote ls-tree --name-only master) == $'.SRCINFO\nPKGBUILD' ]]
[[ $(remote log --format='%ae %ce' master) == '1+Test@users.noreply.github.com 1+Test@users.noreply.github.com' ]]
before=$(remote rev-parse master)
# Repetir no crea otro commit. Una revisión de la receta sí.
bash packaging/aur.sh --push 2>/dev/null | grep 'ya tiene' >/dev/null
[[ $(remote rev-parse master) == "$before" ]]
sed -i 's/^pkgrel=1/pkgrel=2/' target/dist/PKGBUILD
bash packaging/aur.sh --push >/dev/null 2>&1
[[ $(remote rev-parse master~1) == "$before" ]]
# Un archivo público que falta o no coincide, u otra versión, impiden subir.
before=$(remote rev-parse master)
sed -i 's/^pkgrel=2/pkgrel=3/' target/dist/PKGBUILD
touch "$tmp/sin-fuente"
rejected push
rm "$tmp/sin-fuente"
sed -i 's/^pkgver=.*/pkgver=0.0.1/' target/dist/PKGBUILD
rejected push
grep -q 'no corresponde a' "$tmp/log"
[[ $(remote rev-parse master) == "$before" ]]
# No quedan descargas ni clones temporales, tampoco después de un error.
[[ -z $(ls -A "$TMPDIR") ]]
echo "AUR simulado: preparación, subida, correo privado y rechazos."
