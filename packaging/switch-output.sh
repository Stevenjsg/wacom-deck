#!/usr/bin/env bash
# Migración de la sesión local. Mantener el teclado anterior hasta validar los requisitos.
set -euo pipefail
# La orden wacom-deck indica el idioma. Sin ella se usa el de la sesión.
lang=${WACOM_DECK_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}
tr_() { if [[ $lang == es* ]]; then printf '%s\n' "$1"; else printf '%s\n' "$2"; fi; }
fail() { tr_ "$@" >&2; exit 1; }
[[ $EUID -ne 0 && -n ${HYPRLAND_INSTANCE_SIGNATURE:-} ]] || fail "Ejecuta el cambio desde Hyprland, sin sudo." "Run the switch from Hyprland, without sudo."
[[ ${1:-} == rust || ${1:-} == python ]] || fail "Uso: wacom-deck output rust|python" "Usage: wacom-deck output rust|python"
config=${XDG_CONFIG_HOME:-$HOME/.config}
native="$config/wacom-deck/native"
startup="$config/hypr/autostart.lua"
legacy="$HOME/.local/bin/wacom-pad-krita"
cli="${WACOM_DECK_CLI:-$HOME/.local/bin/wacom-deck}"
unit=wacom-deck.service
systemctl --user daemon-reload || fail "No se pudo acceder al gestor de usuario. No se ha cambiado el emisor." "Could not reach the user manager. The emitter was not changed."
exec 9>"$XDG_RUNTIME_DIR/wacom-deck-switch.lock"
flock -n 9 || fail "Ya hay un cambio en curso." "A switch is already in progress."
[[ -x $legacy ]] || fail "Falta el emisor de respaldo $legacy." "The fallback emitter $legacy is missing."
[[ -r /dev/uinput && -w /dev/uinput ]] || fail "La sesión necesita acceso a /dev/uinput." "The session needs access to /dev/uinput."
[[ ! -L $native && ( ! -e $native || ( -f $native && ! -s $native ) ) ]] || fail "Marcador inesperado en $native." "Unexpected marker at $native."

has_keyboard() { grep -Fxq 'N: Name="wacom-pad-krita"' /proc/bus/input/devices; }
wait_keyboard() {
    local state
    for _ in {1..40}; do
        if has_keyboard; then state=on; else state=off; fi
        if [[ $state == "$1" ]]; then return 0; fi
        sleep 0.1
    done
    return 1
}
legacy_pids() {
    # Coincidencia exacta de intérprete y ruta para no detener otros procesos Python.
    local proc
    local -a args
    for proc in /proc/[0-9]*; do
        [[ -O $proc && -r $proc/cmdline ]] || continue
        mapfile -d '' -t args < "$proc/cmdline" 2>/dev/null || continue
        if [[ ${args[0]:-} == /usr/bin/python3 && ${args[1]:-} == "$legacy" ]]; then
            printf '%s\n' "${proc##*/}"
        fi
    done
}
restore() {
    systemctl --user stop "$unit" || return 1
    rm -f -- "$native" || return 1
    if [[ -z $(legacy_pids) ]]; then
        wait_keyboard off || return 1
        nohup "$legacy" </dev/null >"$XDG_RUNTIME_DIR/wacom-pad-krita.log" 2>&1 9>&- &
    fi
    wait_keyboard on || return 1
    systemctl --user start "$unit" || return 1
    tr_ "Python gestiona los atajos. Wacom Deck observa la tableta." "Python handles the shortcuts. Wacom Deck watches the tablet."
}

if [[ $1 == python ]]; then
    restore || fail "Comprueba el emisor anterior y el diario de $unit." "Check the previous emitter and the $unit journal."
    exit 0
fi
"$cli" profiles >/dev/null
systemctl --user start "$unit"
snapshot=$("$cli" status --json)
if jq -e '.read_only == false' <<<"$snapshot" >/dev/null; then
    tr_ "Rust ya gestiona los atajos." "Rust already handles the shortcuts."
    exit 0
fi
jq -e '.connected and .hyprland and .read_only' <<<"$snapshot" >/dev/null ||
    fail "Conecta la tableta y comprueba la conexión de Wacom Deck con Hyprland." "Connect the tablet and check the Wacom Deck connection to Hyprland."
mapfile -t pids < <(legacy_pids)
(( ${#pids[@]} <= 1 )) || fail "Hay varios emisores Python. Revisa la sesión." "There are several Python emitters. Check the session."
if has_keyboard && (( ${#pids[@]} == 0 )); then
    fail "Otro proceso controla el teclado virtual. No se modificó la sesión." "Another process controls the virtual keyboard. The session was not changed."
fi

# Proteger el inicio de sesión sin borrar el script ni reemplazar otros ajustes.
old='o.exec_on_start("test -w /dev/uinput && $HOME/.local/bin/wacom-pad-krita")'
guard='o.exec_on_start("test ! -f ${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/native && test -w /dev/uinput && $HOME/.local/bin/wacom-pad-krita")'
if [[ -f $startup ]] && grep -Fq 'wacom-pad-krita' "$startup"; then
    [[ $(grep -Fc 'wacom-pad-krita' "$startup") == 1 && ! -L $startup ]] ||
        fail "Revisa las entradas de Wacom en $startup." "Check the Wacom entries in $startup."
    if grep -Fxq "$old" "$startup"; then
        [[ -e $startup.before-wacom-deck ]] || cp -n -- "$startup" "$startup.before-wacom-deck"
        tmp=$(mktemp "$startup.XXXXXX")
        awk -v old="$old" -v guard="$guard" '{print ($0==old ? guard : $0)}' "$startup" >"$tmp"
        chmod --reference="$startup" "$tmp"
        mv -- "$tmp" "$startup"
    fi
    grep -Fxq "$guard" "$startup" || fail "Arranque de Wacom desconocido en $startup. No se ha detenido Python." "Unknown Wacom startup line in $startup. Python was not stopped."
fi

rollback() {
    trap - EXIT INT TERM
    tr_ "No se pudo confirmar la salida Rust. Recuperando Python." "Could not confirm the Rust output. Restoring Python." >&2
    restore || tr_ "Comprueba el servicio y $legacy antes de continuar." "Check the service and $legacy before continuing." >&2
    exit 1
}
trap rollback EXIT
trap 'exit 1' INT TERM
if (( ${#pids[@]} == 1 )); then
    kill -TERM "${pids[0]}"
fi
wait_keyboard off
touch "$native"
systemctl --user restart "$unit"
for _ in {1..25}; do
    if "$cli" status --json 2>/dev/null | jq -e '.read_only == false and .connected and .hyprland' >/dev/null && has_keyboard; then
        trap - EXIT INT TERM
        systemctl --user try-restart wacom-deck-panel.service || tr_ "Revisa el panel de Quickshell." "Check the Quickshell panel." >&2
        tr_ "Rust gestiona los atajos. Para volver: wacom-deck output python" "Rust handles the shortcuts. To go back: wacom-deck output python"
        exit 0
    fi
    systemctl --user is-active --quiet "$unit" || break
    sleep 0.2
done
exit 1
