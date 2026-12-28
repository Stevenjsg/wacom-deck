#!/usr/bin/env bash
# Probar el paquete extraído o reproducir la estructura de instalación desde Cargo.
set -euo pipefail
export WACOM_DECK_LANG=es
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
if (( $# )); then
    prefix=$1
    grep -Fxq 'ExecStart=/usr/bin/wacom-deckd --session' "$prefix/lib/systemd/user/wacom-deck.service"
    grep -Fxq 'ExecStart=/usr/share/wacom-deck/start-panel.sh' "$prefix/lib/systemd/user/wacom-deck-panel.service"
    test -x "$prefix/share/wacom-deck/start-panel.sh"
    test -f "$prefix/lib/udev/rules.d/70-wacom-deck.rules"
else
    cd "$(dirname "$0")/.."
    cargo build --locked --offline --workspace -q
    prefix=$tmp/usr
    install -Dm755 target/debug/wacom-deck{,d} -t "$prefix/bin"
    install -Dm644 ui/{*.qml,qmldir} -t "$prefix/share/wacom-deck/ui"
fi
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config XDG_DATA_HOME=$tmp/data PATH="$tmp:$PATH"
cli=$prefix/bin/wacom-deck
root=$XDG_CONFIG_HOME/wacom-deck
"$cli" --version
"$cli" init
[[ ! -e $root/native ]]
echo '# conservar' >> "$root/settings.toml"
mv "$root/profiles/"{krita,dibujo}.toml
sha256sum "$root/settings.toml" "$root/profiles/dibujo.toml" > "$tmp/before"
"$cli" init
sha256sum -c "$tmp/before"
[[ ! -e $root/profiles/krita.toml ]]
"$cli" edit --read | jq -e '.profiles|length==1' >/dev/null
cat > "$tmp/qs" <<'STUB'
#!/usr/bin/env bash
set -eu
[[ $1 == -p && $2 == "$UI/$PANEL.qml" && -r $2 ]]
[[ $PANEL == preview || $WACOM_DECK_CLI == "$CLI" ]]
STUB
chmod +x "$tmp/qs"
export UI="$prefix/share/wacom-deck/ui" CLI=$cli
PANEL=editor "$cli" edit
PANEL=preview "$cli" preview
PANEL=pen "$cli" pen --panel --demo
"$prefix/bin/wacom-deckd" --help >/dev/null
