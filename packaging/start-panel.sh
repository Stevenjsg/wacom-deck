#!/usr/bin/env bash
# El gestor de usuario puede iniciar el servicio antes de importar WAYLAND_DISPLAY.
set -eu
# La orden wacom-deck indica el idioma. Sin ella se usa el de la sesión.
lang=${WACOM_DECK_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}
tr_() { if [[ $lang == es* ]]; then printf '%s\n' "$1"; else printf '%s\n' "$2"; fi; }
ui=$(dirname "$0")/ui/shell.qml
for ((attempt=0; attempt<60; attempt++)); do
    display=${WAYLAND_DISPLAY:-}
    socket=$display
    [[ "$socket" == /* ]] || socket="${XDG_RUNTIME_DIR:?}/$display"
    if [[ -n "$display" && -S "$socket" ]]; then
        exec qs -p "$ui"
    fi
    sleep 0.25
    WAYLAND_DISPLAY=$(systemctl --user show-environment | sed -n 's/^WAYLAND_DISPLAY=//p')
    export WAYLAND_DISPLAY
done
tr_ "Wacom Deck · La sesión Wayland todavía no está disponible." "Wacom Deck · The Wayland session is not available yet." >&2
exit 1
