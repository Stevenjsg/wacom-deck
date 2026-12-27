#!/usr/bin/env bash
# Simular GitHub en un repositorio temporal, sin red ni credenciales.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Test GIT_COMMITTER_NAME=Test
export GIT_AUTHOR_EMAIL=test@users.noreply.github.com
export GIT_COMMITTER_EMAIL=$GIT_AUTHOR_EMAIL
export PATH="$tmp:$PATH"
mkdir -p "$tmp/work/packaging" "$tmp/work/target/dist"
cp packaging/publish.sh "$tmp/work/packaging/"
cat > "$tmp/gh" <<'STUB'
#!/usr/bin/env bash
case "$1" in
    api) echo Test ;;
    repo) echo PUBLIC ;;
    release) touch "$HOME/published" ;;
    *) exit 1 ;;
esac
STUB
chmod +x "$tmp/gh"
cd "$tmp/work"
git init -q -b public
git init -q --bare -b main "$tmp/remote.git"
git config protocol.allow never
git config protocol.file.allow always
git config "url.file://$tmp/remote.git.insteadOf" https://github.com/Test/wacom-deck.git
echo target > .gitignore
git add .gitignore
git commit -qm Inicio
initial=$(git rev-parse HEAD)
git push -q "$tmp/remote.git" HEAD:main
echo prueba > README.md
git add README.md
git commit -qm Entrega
git tag v1.0.0-rc.1
git archive --prefix=wacom-deck-1.0.0rc1/ --format=tar HEAD | gzip -n > target/dist/wacom-deck-1.0.0rc1.tar.gz
(cd target/dist && sha256sum *.tar.gz > SHA256SUMS && cp SHA256SUMS SHA256SUMS.public)
bash packaging/publish.sh Test/wacom-deck
test -e "$HOME/published"
git --git-dir="$tmp/remote.git" merge-base --is-ancestor "$initial" main
git --git-dir="$tmp/remote.git" diff --exit-code main v1.0.0-rc.1
git --git-dir="$tmp/remote.git" diff --exit-code main "$(git rev-parse public)"
rm "$HOME/published"
git fetch -q --no-tags "$tmp/remote.git" main
git switch -q --detach FETCH_HEAD
echo otro >> README.md
git commit -qam 'Cambio independiente'
git push -q "$tmp/remote.git" HEAD:main
if bash packaging/publish.sh Test/wacom-deck >"$tmp/log" 2>&1; then exit 1; fi
grep -q 'cambios adicionales' "$tmp/log"
test ! -e "$HOME/published"
# La entrega ya está en el historial remoto, seguida de un commit independiente.
release=$(git --git-dir="$tmp/remote.git" rev-parse v1.0.0-rc.1)
git --git-dir="$tmp/remote.git" tag -d v1.0.0-rc.1 >/dev/null
latest=$(git rev-parse HEAD)
if bash packaging/publish.sh Test/wacom-deck "$latest" >"$tmp/log" 2>&1; then exit 1; fi
grep -q 'difiere de la entrega' "$tmp/log"
test ! -e "$HOME/published"
bash packaging/publish.sh Test/wacom-deck "$release"
test -e "$HOME/published"
test "$(git --git-dir="$tmp/remote.git" rev-parse main)" = "$latest"
test "$(git --git-dir="$tmp/remote.git" rev-parse v1.0.0-rc.1)" = "$release"
