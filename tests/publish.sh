#!/usr/bin/env bash
# Simular GitHub en un repositorio temporal, sin red ni credenciales.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Test GIT_COMMITTER_NAME=Test
export GIT_AUTHOR_EMAIL=personal@example.com GIT_COMMITTER_EMAIL=personal@example.com
export PATH="$tmp:$PATH" GH_HOST=otro.example.com
mkdir -p "$tmp/work/packaging" "$tmp/work/target/dist" "$tmp/work/crates/cli"
cp packaging/publish.sh "$tmp/work/packaging/"
cat > "$tmp/gh" <<'STUB'
#!/usr/bin/env bash
[[ $GH_HOST == github.com ]] || exit 1
case "$1" in
    api) if [[ $* == *noreply* ]]; then echo "${EMAIL-1+Test@users.noreply.github.com}"; else echo "${LOGIN-Test}"; fi ;;
    repo) echo "${VISIBILITY-PUBLIC}" ;;
    release)
        printf '%s\n' "$@" > "$HOME/published"
        cat "${@: -4:1}" > "$HOME/notes"
        # Los tres últimos son los archivos que se adjuntan.
        cat -- "${@: -3}" >/dev/null ;;
    *) exit 1 ;;
esac
STUB
chmod +x "$tmp/gh"
cd "$tmp/work"
git init -q -b master
git init -q --bare -b main "$tmp/remote.git"
git config protocol.allow never
git config protocol.file.allow always
git config "url.file://$tmp/remote.git.insteadOf" https://github.com/Test/wacom-deck.git
remote() { git --git-dir="$tmp/remote.git" "$@"; }
echo target > .gitignore
git add .gitignore
git commit -qm Inicio
# main tiene el mismo contenido con otro identificador.
initial=$(GIT_AUTHOR_EMAIL=otro@example.com GIT_COMMITTER_EMAIL=otro@example.com git commit-tree 'HEAD^{tree}' -m Inicial)
git push -q "$tmp/remote.git" "$initial:refs/heads/main"

version() {
    printf 'version = "%s"\n' "$1" > crates/cli/Cargo.toml
    printf '# Wacom Deck %s\n\nNovedades %s\n' "$1" "$1" > packaging/release-notes.md
    git add . && git commit -qm "Entrega $1" && git tag -am "Entrega $1" "v$1"
    local arch=${1/-rc./rc}
    rm -f target/dist/*
    git archive --prefix="wacom-deck-$arch/" --format=tar HEAD | gzip -n > "target/dist/wacom-deck-$arch.tar.gz"
    # El paquete compilado solo existe en local. Su .BUILDINFO describe el equipo.
    echo receta > target/dist/PKGBUILD
    echo paquete > "target/dist/wacom-deck-$arch-1-x86_64.pkg.tar.zst"
    sums
}
sums() (
    cd target/dist
    sha256sum ./*.tar.gz ./*.zst PKGBUILD > SHA256SUMS
    sha256sum ./*.tar.gz PKGBUILD > SHA256SUMS.public
)
# Cada rechazo parte de una entrega correcta, así que solo falla por su motivo.
rejected() {
    local before
    before=$(remote for-each-ref)
    if "$@" >"$tmp/log" 2>&1; then echo "Se publicó: $*" >&2; exit 1; fi
    [[ ! -e $HOME/published && $(remote for-each-ref) == "$before" ]] || { echo "Cambió GitHub: $*" >&2; exit 1; }
}
publish() { bash packaging/publish.sh Test/wacom-deck; }
echo uno > README.md
git add . && git commit -qm 'Cambio intermedio'
version 1.0.0-rc.2
bash packaging/publish.sh Test/wacom-deck >/dev/null 2>&1
grep -qx -- --prerelease "$HOME/published"
grep -qx 'Novedades 1.0.0-rc.2' "$HOME/notes"
test "$(tail -3 "$HOME/published")" = $'wacom-deck-1.0.0rc2.tar.gz\nPKGBUILD\nSHA256SUMS.public'
remote merge-base --is-ancestor "$initial" main
test "$(remote rev-parse 'main^{tree}')" = "$(git rev-parse 'HEAD^{tree}')"
test "$(remote rev-parse main)" = "$(remote rev-parse v1.0.0-rc.2)"
# Cada commit se conserva por separado y sin el correo personal.
test "$(remote log --format=%s "$initial..main")" = $'Entrega 1.0.0-rc.2\nCambio intermedio'
test "$(remote log --format='%ae %ce' "$initial..main" | sort -u)" = '1+Test@users.noreply.github.com 1+Test@users.noreply.github.com'
# Tampoco queda en otro objeto, como una etiqueta anotada.
if remote cat-file --batch-all-objects --batch | grep -a personal@ >/dev/null; then exit 1; fi
rm "$HOME/published"
rejected publish
grep -q 'ya está publicada' "$tmp/log"
# Otra entrega continúa sobre main. Una versión final no es preliminar.
before=$(remote rev-parse main)
version 1.0.0
dist=$tmp/work/target/dist
cp -r "$dist" "$tmp/dist"
restore() { rm -r "$dist"; cp -r "$tmp/dist" "$dist"; }
# La cuenta, el repositorio y el correo privado se comprueban antes de subir.
rejected bash packaging/publish.sh
rejected bash packaging/publish.sh Test/otro
LOGIN=Otra rejected publish
VISIBILITY=PRIVATE rejected publish
for address in personal@example.com null+null@users.noreply.github.com '1+Test@users.noreply.github.com.example.com' ''; do
    EMAIL=$address rejected publish
done
# El archivo fuente debe proceder de la etiqueta, aunque sus sumas coincidan.
echo otro > "$dist/wacom-deck-1.0.0.tar.gz"
sums
rejected publish
restore
for file in PKGBUILD wacom-deck-1.0.0-1-x86_64.pkg.tar.zst; do
    echo otra >> "$dist/$file"
    rejected publish
    restore
done
# Las sumas públicas también se comprueban antes de subir la etiqueta.
echo "$(printf '0%.0s' {1..64})  PKGBUILD" >> "$dist/SHA256SUMS.public"
rejected publish
rm "$dist/SHA256SUMS.public"
rejected publish
restore
sed -i '1s/1.0.0/0.9.0/' packaging/release-notes.md
rejected publish
grep -q 'Faltan las novedades de 1.0.0' "$tmp/log"
git checkout -q packaging/release-notes.md
git tag -d v1.0.0 >/dev/null
rejected publish
git tag v1.0.0
# Funciona desde cualquier carpeta.
(cd / && bash "$tmp/work/packaging/publish.sh" Test/wacom-deck) >/dev/null 2>&1
test "$(remote rev-parse main~1)" = "$before"
grep -qx -- --latest "$HOME/published"
rm "$HOME/published"
# Un cambio ajeno en main impide publicar.
git fetch -q --no-tags "$tmp/remote.git" main
other=$(git commit-tree "$initial^{tree}" -p FETCH_HEAD -m Ajeno)
mkdir "$tmp/other" && echo ajeno > "$tmp/other/ajeno"
blob=$(git hash-object -w "$tmp/other/ajeno")
other=$(git commit-tree "$(printf '100644 blob %s\tajeno\n' "$blob" | git mktree)" -p "$other" -m Ajeno)
git push -q "$tmp/remote.git" "$other:refs/heads/main"
version 1.0.1
rejected publish
grep -q 'cambios adicionales' "$tmp/log"
test "$(remote rev-parse main)" = "$other"
# Una versión con otro formato no se publica aunque todo lo demás coincida.
git push -qf "$tmp/remote.git" "$(git commit-tree 'HEAD^{tree}' -m Base):refs/heads/main"
version 1.1
rejected publish
echo "Publicación simulada: historial, correo privado, sumas y rechazos sin cambios en GitHub."
