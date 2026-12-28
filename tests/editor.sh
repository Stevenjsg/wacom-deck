#!/usr/bin/env bash
# Usar únicamente archivos temporales. No inicia el servicio ni crea teclados.
set -euo pipefail
export WACOM_DECK_LANG=es
cd "$(dirname "$0")/.."
cargo build --offline --locked --quiet -p wacom-deck
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME=$tmp
root=$tmp/wacom-deck
mkdir -p "$root/profiles"
cp Docs/krita.toml "$root/profiles/"
cp packaging/settings.toml "$root/"
cli=target/debug/wacom-deck
"$cli" edit --read > "$tmp/before"
jq -e '.kritaPoint == null' "$tmp/before" >/dev/null
echo 'tabletPressureCurve=0,0;0.4,0.58;1,1;' > "$tmp/kritarc"
cp "$tmp/kritarc" "$tmp/unchanged"
"$cli" edit --read | jq -e '.kritaPoint == [0.4,0.58]' >/dev/null
cmp "$tmp/unchanged" "$tmp/kritarc"
echo 'tabletPressureCurve=0,0;1,NaN;1,1;' > "$tmp/kritarc"
"$cli" edit --read | jq -e '.kritaPoint == null' >/dev/null
jq -c '.profiles[0] | .data.buttons["1"].keys=["KEY_FAKE"]' "$tmp/before" > "$tmp/edit"
if "$cli" edit --save krita.toml < "$tmp/edit" 2>"$tmp/error"; then exit 1; fi
grep -q KEY_FAKE "$tmp/error"
cmp Docs/krita.toml "$root/profiles/krita.toml"
test ! -d "$root/backups"
jq -c '.profiles[0] | .data.buttons["1"].keys=["KEY_LEFTCTRL","KEY_X"] |
  .data.buttons["1"].name="Cortar #1" | .data.ring.modes[1].step=9 |
  .data.ring.notification_ms=600 | .data.expresskeys.hold_ms=280 |
  .data.pen.enabled=false' "$tmp/before" > "$tmp/edit"
copy=$("$cli" edit --save krita.toml < "$tmp/edit")
cmp Docs/krita.toml "$copy"
grep -q '^# Los botones' "$root/profiles/krita.toml"
"$cli" edit --read | jq -e --slurpfile request "$tmp/edit" '.profiles[0].data == $request[0].data' >/dev/null
if "$cli" edit --save krita.toml < "$tmp/edit" 2>"$tmp/error"; then exit 1; fi
grep -q 'cambió fuera' "$tmp/error"
if "$cli" edit --save ../settings.toml < "$tmp/edit" 2>"$tmp/error"; then exit 1; fi
jq -c '.system | .data.expresskeys.hold_ms=810 | .data.bluetooth.hold_ms=1250' "$tmp/before" > "$tmp/change"
copy=$("$cli" edit --save settings.toml < "$tmp/change")
cmp packaging/settings.toml "$copy"
"$cli" settings krita | grep -q 'hold_ms = 280'
"$cli" settings krita | grep -A1 '^\[bluetooth\]' | grep -q 'hold_ms = 1250'
"$cli" edit --read | jq -c '.profiles[0] | del(.data.expresskeys.hold_ms)' > "$tmp/change"
"$cli" edit --save krita.toml < "$tmp/change" >/dev/null
"$cli" settings krita | grep -q 'hold_ms = 810'
# El menú radial se añade, se edita y se retira sin tocar el resto del archivo.
cp "$root/profiles/krita.toml" "$tmp/sin-menu"
if WACOM_DECK_MODEL=PTH-660 "$cli" preview --menu --json 2>"$tmp/error"; then exit 1; fi
grep -q 'menú radial' "$tmp/error"
"$cli" edit --read | jq -c '.profiles[0] | .data.menu={button:8,items:{"1":{name:"Guardar",keys:["KEY_LEFTCTRL","KEY_S"]},"2":{name:"Espejo",keys:["KEY_M"]},"3":{name:"Vista",keys:["KEY_2"]}}}' > "$tmp/change"
"$cli" edit --save krita.toml < "$tmp/change" >/dev/null
WACOM_DECK_MODEL=PTH-660 "$cli" preview --menu --json |
    jq -se 'length==5 and .[0].menu.selected==null and [.[1:4][].menu.selected]==[1,2,3] and .[4].menu==null and (map(.map_visible)|any|not)' >/dev/null
WACOM_DECK_MODEL=PTK670 "$cli" preview --menu --json | jq -se '[.[1:4][].menu.selected]==[1,2,3]' >/dev/null
if WACOM_DECK_MODEL=CTL-4100 "$cli" preview --menu --json >/dev/null 2>&1; then exit 1; fi
"$cli" simulate krita "$root/profiles" +8 18 42 -8 > "$tmp/simulated"
grep -q '^Menú · 2 · Espejo$' "$tmp/simulated"
grep -q '^↓ KEY_M$' "$tmp/simulated"
"$cli" edit --read | jq -c '.profiles[0] | .data.menu.items |= del(.["3"])' > "$tmp/change"
"$cli" edit --save krita.toml < "$tmp/change" >/dev/null
"$cli" edit --read | jq -e '.profiles[0].data.menu.items|length==2' >/dev/null
"$cli" edit --read | jq -c '.profiles[0] | del(.data.menu)' > "$tmp/change"
"$cli" edit --save krita.toml < "$tmp/change" >/dev/null
diff -B "$tmp/sin-menu" "$root/profiles/krita.toml"
sed 's/Krita/Otro/g;s/krita/otro/g' Docs/krita.toml > "$root/profiles/otro.toml"
"$cli" edit --read | jq -c '.profiles[] | select(.file=="otro.toml") | .data.profile.applications=["krita"]' > "$tmp/change"
if "$cli" edit --save otro.toml < "$tmp/change" 2>"$tmp/error"; then exit 1; fi
grep -q 'clase duplicada' "$tmp/error"
# Crear un perfil nuevo a partir de una copia sin tocar la fuente.
cp "$root/profiles/krita.toml" "$tmp/source"
"$cli" edit --read | jq -c '.profiles[] | select(.file=="krita.toml") |
    .data.profile={name:"Inkscape", applications:["org.inkscape.Inkscape"]}' > "$tmp/new"
reject_create() {
    if "$cli" edit --create krita.toml "$1" < "$tmp/new" 2>"$tmp/error"; then exit 1; fi
}
for dest in ../test.toml /tmp/test.toml settings.toml .toml otro.toml invalid; do
    reject_create "$dest"
done
ln -s "$tmp/source" "$root/profiles/link.toml"
reject_create link.toml
unlink "$root/profiles/link.toml"
"$cli" edit --create krita.toml inkscape.toml < "$tmp/new"
cmp "$tmp/source" "$root/profiles/krita.toml"
"$cli" edit --read | jq -e --slurpfile request "$tmp/new" '.profiles[] | select(.file=="inkscape.toml") | .data == $request[0].data' >/dev/null
reject_create inkscape.toml
reject_create copia.toml
grep -q 'perfil duplicado' "$tmp/error"
sed -i 's/"Inkscape"/"Prueba"/' "$tmp/new"
reject_create copia.toml
grep -q 'clase duplicada' "$tmp/error"
echo '# cambio externo' >> "$root/profiles/krita.toml"
reject_create copia.toml
grep -q 'cambió fuera' "$tmp/error"
test ! -e "$root/profiles/copia.toml"
test -z "$(find "$root/profiles" -name '.wd-*.tmp')"
"$cli" profiles
echo "Guardado, validación, herencia, copias y conflictos comprobados."
