#!/usr/bin/env bash
# La prueba usa un inventario, un gestor de sesión y un emisor ficticios.
set -euo pipefail
export WACOM_DECK_LANG=es
cd "$(dirname "$0")/.."
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
export HOME=$temp XDG_CONFIG_HOME=$temp/config XDG_RUNTIME_DIR=$temp/run HYPRLAND_INSTANCE_SIGNATURE=test
export PATH="$temp/.local/bin:$PATH"
mkdir -p "$HOME"/{config/hypr,config/wacom-deck,.local/bin,run,proc/bus/input}
touch "$HOME/uinput" "$HOME/proc/bus/input/devices"
# No se consulta /proc real ni se envían señales durante la prueba.
sed -e 's@/proc/@$HOME/proc/@g' -e 's@-r /dev/uinput \&\& -w /dev/uinput@-r "$HOME/uinput" \&\& -w "$HOME/uinput"@' \
    -e 's/kill -TERM/mock_stop/' packaging/switch-output.sh > "$HOME/switch"
mock_stop() {
    [[ $1 == 9876 ]] || exit 1
    rm -rf "$HOME/proc/9876"
    : > "$HOME/proc/bus/input/devices"
}
export -f mock_stop
cat > "$HOME/.local/bin/systemctl" <<'STUB'
#!/usr/bin/env bash
if [[ $2 == restart ]]; then
    [[ -z ${FAIL_START:-} ]] || exit 1
    [[ ! -s $HOME/proc/bus/input/devices ]] || exit 1
    echo 'N: Name="wacom-pad-krita"' > "$HOME/proc/bus/input/devices"
elif [[ $2 == stop && ! -d $HOME/proc/9876 ]]; then
    : > "$HOME/proc/bus/input/devices"
fi
STUB
cat > "$HOME/.local/bin/wacom-deck" <<'STUB'
#!/usr/bin/env bash
if [[ $1 == status ]]; then
    ro=true
    if [[ -f $HOME/config/wacom-deck/native ]]; then ro=false; fi
    printf '{"connected":true,"hyprland":true,"read_only":%s}\n' "$ro"
fi
STUB
cat > "$HOME/.local/bin/wacom-pad-krita" <<'STUB'
#!/usr/bin/env bash
mkdir -p "$HOME/proc/9876"
printf '/usr/bin/python3\0%s\0' "$0" > "$HOME/proc/9876/cmdline"
echo 'N: Name="wacom-pad-krita"' > "$HOME/proc/bus/input/devices"
STUB
chmod +x "$HOME/.local/bin/"*
startup="$HOME/config/hypr/autostart.lua"
cat > "$startup" <<'LUA'
-- Conservar esta línea.
o.exec_on_start("test -w /dev/uinput && $HOME/.local/bin/wacom-pad-krita")
LUA
wacom-pad-krita
bash "$HOME/switch" rust
[[ -f $HOME/config/wacom-deck/native && ! -d $HOME/proc/9876 ]]
luac -p "$startup"
grep -q 'Conservar esta línea' "$startup"
grep -q 'wacom-deck/native' "$startup"
bash "$HOME/switch" python
[[ ! -e $HOME/config/wacom-deck/native && -d $HOME/proc/9876 ]]
if FAIL_START=1 bash "$HOME/switch" rust; then exit 1; fi
[[ ! -e $HOME/config/wacom-deck/native && -d $HOME/proc/9876 ]]
echo "Cambio, vuelta y recuperación comprobados."
