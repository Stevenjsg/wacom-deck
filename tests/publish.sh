#!/usr/bin/env bash
# Simular GitHub en un repositorio temporal, sin red ni credenciales.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Test GIT_COMMITTER_NAME=Test
export GIT_AUTHOR_EMAIL=personal@example.com GIT_COMMITTER_EMAIL=personal@example.com
export PATH="$tmp:$PATH"
mkdir -p "$tmp/work/packaging" "$tmp/work/target/dist" "$tmp/work/crates/cli"
cp packaging/publish.sh "$tmp/work/packaging/"
cat > "$tmp/gh" <<'STUB'
#!/usr/bin/env bash
case "$1" in
    api) if [[ $* == *noreply* ]]; then echo 1+Test@users.noreply.github.com; else echo Test; fi ;;
    repo) echo PUBLIC ;;
    release) printf '%s\n' "$@" > "$HOME/published"; cat "${@: -4:1}" > "$HOME/notes" ;;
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
initial=$(GIT_AUTHOR_EMAIL=otro@example.com git commit-tree 'HEAD^{tree}' -m Inicial)
git push -q "$tmp/remote.git" "$initial:refs/heads/main"

version() {
    printf 'version = "%s"\n' "$1" > crates/cli/Cargo.toml
    printf '# Wacom Deck %s\n\nNovedades %s\n' "$1" "$1" > packaging/release-notes.md
    git add . && git commit -qm "Entrega $1" && git tag "v$1"
    local arch=${1/-rc./rc}
    rm -f target/dist/*
    git archive --prefix="wacom-deck-$arch/" --format=tar HEAD | gzip -n > "target/dist/wacom-deck-$arch.tar.gz"
    (cd target/dist && sha256sum ./*.tar.gz > SHA256SUMS && cp SHA256SUMS SHA256SUMS.public)
}
echo uno > README.md
git add . && git commit -qm 'Cambio intermedio'
version 1.0.0-rc.2
bash packaging/publish.sh Test/wacom-deck >/dev/null 2>&1
grep -qx -- --prerelease "$HOME/published"
grep -qx 'Novedades 1.0.0-rc.2' "$HOME/notes"
remote merge-base --is-ancestor "$initial" main
test "$(remote rev-parse 'main^{tree}')" = "$(git rev-parse 'HEAD^{tree}')"
test "$(remote rev-parse main)" = "$(remote rev-parse v1.0.0-rc.2)"
# Cada commit se conserva por separado y sin el correo personal.
test "$(remote log --format=%s "$initial..main")" = $'Entrega 1.0.0-rc.2\nCambio intermedio'
test "$(remote log --format='%ae %ce' "$initial..main" | sort -u)" = '1+Test@users.noreply.github.com 1+Test@users.noreply.github.com'
rm "$HOME/published"
if bash packaging/publish.sh Test/wacom-deck >"$tmp/log" 2>&1; then exit 1; fi
grep -q 'ya está publicada' "$tmp/log"
# Otra entrega continúa sobre main. Una versión final no es preliminar.
before=$(remote rev-parse main)
version 1.0.0
bash packaging/publish.sh Test/wacom-deck >/dev/null 2>&1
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
if bash packaging/publish.sh Test/wacom-deck >"$tmp/log" 2>&1; then exit 1; fi
grep -q 'cambios adicionales' "$tmp/log"
test ! -e "$HOME/published"
test "$(remote rev-parse main)" = "$other"
echo "Publicación simulada: historial, correo privado y rechazo de cambios ajenos."
