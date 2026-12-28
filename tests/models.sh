#!/usr/bin/env bash
set -euo pipefail
export WACOM_DECK_LANG=es
cd "$(dirname "$0")/.."
cargo build --offline --locked --quiet -p wacom-deck
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME=$tmp
root=$tmp/wacom-deck
mkdir -p "$root/profiles"
cp Docs/krita.toml "$root/profiles"
cli=target/debug/wacom-deck
"$cli" edit --read | jq -c '.profiles[0] | .data.devices={"CTL-4100":{keys:[8,3]},PTK670:{dial2:[4,3,2]}}' > "$tmp/save"
"$cli" edit --save krita.toml < "$tmp/save" >/dev/null
"$cli" edit --read | jq -c '.profiles[0] | .data.devices["CTL-4100"].keys=[8,2]' > "$tmp/save"
"$cli" edit --save krita.toml < "$tmp/save" >/dev/null
WACOM_DECK_MODEL=CTL-4100 "$cli" preview --json | jq -e '(.buttons|length)==4 and .buttons[0].keys==["KEY_SPACE"] and .mode==null' >/dev/null
WACOM_DECK_MODEL=PTK670 "$cli" preview --ring --json | jq -se 'length==6 and .[0].total==3' >/dev/null
WACOM_DECK_MODEL=PTK670 "$cli" simulate krita "$root/profiles" dial2:1 | grep KEY_PAGEUP >/dev/null
WACOM_DECK_MODEL=PTH-660 "$cli" preview --json | jq -e '(.buttons|length)==8 and .battery==null and .buttons[0].name=="Deshacer" and .total==4' >/dev/null
"$cli" edit --read | jq -c '.profiles[0] | .data.devices.PTK670.dial1=[9]' > "$tmp/save"
if "$cli" edit --save krita.toml < "$tmp/save" 2>"$tmp/error"; then exit 1; fi
grep -q 'fuera de rango' "$tmp/error"
echo "Perfiles clásicos, reasignaciones y simulación multimodelo comprobados."
WACOM_DECK_TRANSPORT=bluetooth WACOM_DECK_MODEL=PTH-660 "$cli" preview --json | jq -e '.experimental and .transport=="bluetooth" and .map_visible and .battery.percent==80 and .buttons[0].touched and (.buttons[0].pressed | not)' >/dev/null
if WACOM_DECK_TRANSPORT=bluetooth WACOM_DECK_MODEL=CTL-4100 "$cli" preview --json >/dev/null 2>&1; then exit 1; fi
WACOM_DECK_MODEL=PTK670 "$cli" show krita "$root/profiles" > "$tmp/show"
grep -A1 '^Dial 2$' "$tmp/show" | grep '^1 .*KEY_PAGEUP' >/dev/null
