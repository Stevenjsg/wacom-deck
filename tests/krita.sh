#!/usr/bin/env bash
# No abre Krita ni utiliza los directorios reales de configuración o datos.
set -euo pipefail
export WACOM_DECK_LANG=es
cd "$(dirname "$0")/.."
cargo build --offline --locked --quiet -p wacom-deck
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data"
input="$XDG_DATA_HOME/krita/input"
config="$XDG_CONFIG_HOME/kritarc"
mkdir -p "$input" "$XDG_CONFIG_HOME/wacom-deck/profiles" "$tmp/bin"
cp Docs/krita.toml "$XDG_CONFIG_HOME/wacom-deck/profiles"
cp packaging/settings.toml "$XDG_CONFIG_HOME/wacom-deck/"
cat > "$config" <<'EOF'
currentInputProfile=Prueba
tabletPressureCurve=0,0;0.4,0.58;1,1;
otro=123
[Otra sección]
tabletPressureCurve=conservar
EOF
cat > "$input/prueba.profile" <<'EOF'
[General]
name=Prueba
version=6
[Pan Canvas]
0={0;2;[];2;0;0}
1={0;2;[20];1;0;0}
[Alternate Invocation]
0={4;2;[];4;0;0}
1={5;2;[1000021];2;0;0}
EOF
cp "$config" "$tmp/before"
cp "$input/prueba.profile" "$tmp/source"
cat > "$tmp/bin/pgrep" <<'EOF'
#!/usr/bin/env bash
if [[ -f "$XDG_CONFIG_HOME/stop" ]]; then
    rm "$XDG_CONFIG_HOME/stop"
    exit 1
fi
# Otro programa cambia kritarc entre la primera comprobación y la última.
if [[ -f "$XDG_CONFIG_HOME/edit" ]]; then
    mv "$XDG_CONFIG_HOME/edit" "$XDG_CONFIG_HOME/edit2"
elif [[ -f "$XDG_CONFIG_HOME/edit2" ]]; then
    rm "$XDG_CONFIG_HOME/edit2"
    sed -i 's/otro=123/otro=124/' "$XDG_CONFIG_HOME/kritarc"
fi
exit "${MOCK_STATUS:-1}"
EOF
chmod +x "$tmp/bin/pgrep"
export PATH="$tmp/bin:$PATH"
cli=target/debug/wacom-deck
state() { "$cli" edit --krita; }
apply() { "$cli" edit --krita "$(state | jq -r .token)" "$@"; }
reject() {
    if apply "$@" > /dev/null 2>"$tmp/error"; then echo "Se aceptó $*"; exit 1; fi
}
state | jq -e '.point==[0.4,0.58] and .buttons==[1,2] and (.undoCurve|not)' >/dev/null
old=$(state | jq -r .token)
MOCK_STATUS=0 reject curve 0.3 0.7
grep -q 'Cierra Krita' "$tmp/error"
MOCK_STATUS=2 reject buttons 2 3
grep -q 'comprobar' "$tmp/error"
reject curve 0 0
reject curve 0.2 NaN
reject buttons 0 4
grep -q 'Acción desconocida' "$tmp/error"
reject buttons 1 2
grep -q 'Revisa las asignaciones' "$tmp/error"
touch "$XDG_CONFIG_HOME/edit"
reject curve 0.3 0.7
grep -q 'cambió fuera' "$tmp/error"
sed -i 's/otro=124/otro=123/' "$config"
cmp "$config" "$tmp/before"
touch "$XDG_CONFIG_HOME/stop"
MOCK_STATUS=0 reject buttons 3 2
test ! -e "$input/wacomdeck1.profile"
cmp "$config" "$tmp/before"
apply curve 0.32 0.75 | jq -e '.point==[0.32,0.75] and .undoCurve' >/dev/null
# No se deshace un cambio posterior hecho desde Krita.
cp "$config" "$tmp/changed"
sed -i 's/0.32,0.75/0.33,0.75/' "$config"
state | jq -e '.point==[0.33,0.75] and (.undoCurve|not)' >/dev/null
cp "$tmp/changed" "$config"
if "$cli" edit --krita "$old" buttons 0 1 2>"$tmp/error"; then exit 1; fi
grep -q 'cambió' "$tmp/error"
grep -qx 'tabletPressureCurve=conservar' "$config"
echo 'preservar' > "$input/wacomdeck1.profile"
apply buttons 3 1 | jq -e '.buttons==[3,1] and .name=="Wacom Deck 2" and .undoButtons and .undoCurve' >/dev/null
grep -qx preservar "$input/wacomdeck1.profile"
grep -Fxq '1={5;2;[1000021];2;0;0}' "$input/wacomdeck2.profile"
grep -Fxq '1={0;2;[20];1;0;0}' "$input/wacomdeck2.profile"
cmp "$input/prueba.profile" "$tmp/source"
apply undo-curve | jq -e '.point==[0.4,0.58] and .buttons==[3,1]' >/dev/null
apply undo-buttons | jq -e '.name=="Prueba" and .buttons==[1,2]' >/dev/null
cmp "$config" "$tmp/before"
apply buttons 0 0 | jq -e '.buttons==[0,0]' >/dev/null
apply undo-buttons >/dev/null
# El nombre interno debe coincidir con el que usa Krita.
sed -i 's/name=Prueba/name=Otra/' "$input/prueba.profile"
state | jq -e '.buttons==null' >/dev/null
sed 's/version=6/version=5/' "$tmp/source" > "$input/prueba.profile"
state | jq -e '.buttons==null' >/dev/null
reject buttons 2 3
sed -i 's/0.4,0.58/0.2,0.4;0.4,0.58/' "$config"
reject curve 0.4 0.5
mv "$config" "$tmp/real"
ln -s "$tmp/real" "$config"
reject curve 0.1 0.2
echo "Krita · Lectura, bloqueo, copias, conflictos y restauraciones comprobados."
