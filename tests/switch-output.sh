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
    -e 's/kill -TERM/mock_stop/' -e 's/sleep 0\.[12]/sleep 0.01/' packaging/switch-output.sh > "$HOME/switch"
mock_stop() {
    [[ $1 == 9876 ]] || exit 1
    rm -rf "$HOME/proc/9876"
    [[ -z ${KEEP:-} ]] || return 0
    : > "$HOME/proc/bus/input/devices"
}
export -f mock_stop
cat > "$HOME/.local/bin/systemctl" <<'STUB'
#!/usr/bin/env bash
echo "${*:2}" >> "$HOME/calls"
# FAIL enumera las órdenes que fallan, y SIGNAL interrumpe el cambio a medias.
[[ " ${FAIL:-} " != *" $2 "* ]] || exit 1
if [[ $2 == restart ]]; then
    if [[ -n ${SIGNAL:-} ]]; then kill -s "$SIGNAL" $PPID; exit 0; fi
    [[ -z ${NO_KEYBOARD:-} ]] || exit 0
    [[ ! -s $HOME/proc/bus/input/devices ]] || exit 1
    echo 'N: Name="wacom-pad-krita"' > "$HOME/proc/bus/input/devices"
elif [[ $2 == stop && -z ${KEEP:-} && ! -d $HOME/proc/9876 ]]; then
    : > "$HOME/proc/bus/input/devices"
fi
STUB
cat > "$HOME/.local/bin/wacom-deck" <<'STUB'
#!/usr/bin/env bash
echo "cli $1" >> "$HOME/calls"
[[ " ${FAIL:-} " != *" $1 "* ]] || exit 1
if [[ $1 == status && -n ${STATUS:-} ]]; then
    echo "$STATUS"
elif [[ $1 == status ]]; then
    ro=true
    if [[ -f $HOME/config/wacom-deck/native ]]; then ro=false; fi
    printf '{"connected":true,"hyprland":true,"read_only":%s}\n' "$ro"
fi
STUB
cat > "$HOME/.local/bin/wacom-pad-krita" <<'STUB'
#!/usr/bin/env bash
echo emisor >> "$HOME/calls"
# El emisor sigue vivo tras el cambio y no debe retener su bloqueo.
if [[ -e /proc/self/fd/9 ]]; then echo bloqueo >> "$HOME/calls"; fi
[[ -z ${MUTE:-} ]] || exit 0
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
chmod 640 "$startup"
cp "$startup" "$HOME/startup"
native=$HOME/config/wacom-deck/native
legacy=$HOME/.local/bin/wacom-pad-krita
inventory=$HOME/proc/bus/input/devices
run() { : > "$HOME/calls"; bash "$HOME/switch" "$@" > "$HOME/out" 2>&1; }
says() { grep -F -- "$1" "$HOME/out" >/dev/null || { echo "Falta «$1»:" >&2; cat "$HOME/out" >&2; exit 1; }; }
called() { grep -Fx -- "$1" "$HOME/calls" >/dev/null; }
python_active() { [[ ! -e $native && -d $HOME/proc/9876 && -s $inventory ]]; }
# Cada rechazo parte de una sesión que podría cambiar. No debe tocar nada.
rejected() {
    local text=$1
    shift
    if run "$@"; then echo "Se aceptó: $text" >&2; exit 1; fi
    [[ -z $text ]] || says "$text"
    if called "stop wacom-deck.service" || called "restart wacom-deck.service"; then exit 1; fi
    cmp "$startup" "$HOME/startup"
    [[ ! -e $startup.before-wacom-deck ]]
}
wacom-pad-krita

# Requisitos previos.
rejected 'Uso: wacom-deck output'
rejected 'Uso: wacom-deck output' otro
HYPRLAND_INSTANCE_SIGNATURE='' rejected 'desde Hyprland' rust
FAIL=daemon-reload rejected 'gestor de usuario' rust
exec 8>"$XDG_RUNTIME_DIR/wacom-deck-switch.lock"
flock 8
rejected 'Ya hay un cambio en curso' rust
exec 8>&-
chmod -x "$legacy"
rejected 'Falta el emisor de respaldo' rust
chmod +x "$legacy"
for mode in 000 200 400; do
    chmod $mode "$HOME/uinput"
    rejected 'acceso a /dev/uinput' rust
done
chmod 600 "$HOME/uinput"
ln -s "$HOME/uinput" "$native"
rejected 'Marcador inesperado' rust
[[ -L $native ]]
unlink "$native"
ln -s no-existe "$native"
rejected 'Marcador inesperado' rust
unlink "$native"
mkdir "$native"
rejected 'Marcador inesperado' rust
rmdir "$native"
echo ajeno > "$native"
rejected 'Marcador inesperado' rust
rm "$native"
python_active

# Estado del servicio y de los emisores.
FAIL=profiles rejected '' rust
FAIL=start rejected '' rust
called 'start wacom-deck.service'
for status in '"connected":false,"hyprland":true' '"connected":true,"hyprland":false'; do
    STATUS="{$status,\"read_only\":true}" rejected 'Conecta la tableta' rust
done
mkdir "$HOME/proc/9877"
cp "$HOME/proc/9876/cmdline" "$HOME/proc/9877/"
rejected 'varios emisores Python' rust
# Otro script o intérprete, o un proceso ilegible, no es el emisor.
printf '/usr/bin/python3\0/otro/wacom-pad-krita\0' > "$HOME/proc/9877/cmdline"
mkdir "$HOME/proc/9878" "$HOME/proc/9879"
printf '/usr/bin/vim\0%s\0' "$legacy" > "$HOME/proc/9878/cmdline"
cp "$HOME/proc/9876/cmdline" "$HOME/proc/9879/"
chmod 000 "$HOME/proc/9879/cmdline"
mv "$HOME/proc/9876" "$HOME/oculto"
rejected 'Otro proceso controla el teclado' rust
mv "$HOME/oculto" "$HOME/proc/9876"

# Arranque de sesión que no se reconoce.
cp -p "$startup" "$HOME/valido"
invalid() {
    cp "$startup" "$HOME/startup"
    rejected "$1" rust
    rm "$startup"
    cp -p "$HOME/valido" "$startup"
}
tail -1 "$HOME/valido" >> "$startup"
invalid 'Revisa las entradas'
rm "$startup"
ln -s "$HOME/valido" "$startup"
invalid 'Revisa las entradas'
echo 'exec wacom-pad-krita' > "$startup"
invalid 'Arranque de Wacom desconocido'
python_active

run rust
says 'Rust gestiona los atajos'
called 'try-restart wacom-deck-panel.service'
[[ -f $native && ! -s $native && ! -d $HOME/proc/9876 ]]
luac -p "$startup"
grep -q 'Conservar esta línea' "$startup"
grep -q 'wacom-deck/native' "$startup"
[[ $(stat -c %a "$startup") == 640 ]]
cmp "$HOME/valido" "$startup.before-wacom-deck"
[[ $(find "$HOME/config/hypr" -type f | wc -l) == 2 ]]
# Repetirlo no reinicia nada.
run rust
says 'Rust ya gestiona los atajos'
if called 'restart wacom-deck.service'; then exit 1; fi

run python
says 'Python gestiona los atajos'
python_active
called emisor
if called bloqueo; then exit 1; fi
# Si Python ya está activo no se abre otro.
run python
python_active
if called emisor; then exit 1; fi

# Un fallo a medias recupera Python, también si se interrumpe.
recovered() {
    if run rust; then exit 1; fi
    says 'Recuperando Python'
    says 'Python gestiona los atajos'
    python_active
    called emisor
}
FAIL=restart recovered
FAIL=is-active NO_KEYBOARD=1 recovered
NO_KEYBOARD=1 recovered
SIGNAL=TERM recovered
SIGNAL=INT recovered
# El servicio responde pero sigue sin tableta.
STATUS='{"connected":true,"hyprland":true,"read_only":true}' recovered
# La copia del primer cambio no se sustituye.
cmp "$HOME/valido" "$startup.before-wacom-deck"
# Si tampoco se puede recuperar, se indica qué comprobar.
if FAIL='restart stop' run rust; then exit 1; fi
says 'Comprueba el servicio y'
rm "$native"
: > "$inventory"
broken() {
    if run python; then exit 1; fi
    says 'Comprueba el emisor anterior'
}
MUTE=1 broken
called emisor
FAIL=start broken
called emisor
FAIL=stop broken
if called emisor; then exit 1; fi
run python
python_active
# Un teclado que no desaparece impide abrir el segundo.
run rust
KEEP=1 broken
if called emisor; then exit 1; fi
run python
python_active
# Rust tampoco arranca mientras siga el teclado de Python.
if KEEP=1 run rust; then exit 1; fi
says 'Recuperando Python'
if called 'restart wacom-deck.service'; then exit 1; fi
rm -f "$native"
: > "$inventory"
run python
python_active
# Si el marcador no se puede borrar, la vuelta no se da por buena.
run rust
chmod 500 "${native%/*}"
broken
chmod 700 "${native%/*}"
[[ -f $native ]]
if called emisor; then exit 1; fi
run python
python_active
# Si el servicio termina no se agota la espera.
if FAIL=is-active NO_KEYBOARD=1 run rust; then exit 1; fi
[[ $(grep -c '^cli status$' "$HOME/calls") == 2 ]]
python_active
# Sin entradas de Wacom, o sin archivo de arranque, no hay nada que proteger.
echo '-- Otra cosa.' > "$startup"
run rust
[[ -f $native && $(cat "$startup") == '-- Otra cosa.' ]]
run python
rm "$startup"
run rust
[[ -f $native && ! -e $startup ]]
run python
WACOM_DECK_LANG=en run python
says 'Python handles the shortcuts'
# El panel se puede revisar después, el cambio ya es válido.
FAIL=try-restart run rust
says 'Revisa el panel'
says 'Rust gestiona los atajos'
echo "Cambio, vuelta, rechazos sin efectos y recuperación comprobados."
