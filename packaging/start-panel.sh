#!/usr/bin/env bash
# El gestor de usuario puede iniciar el servicio antes de importar WAYLAND_DISPLAY.
set -eu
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
echo "Wacom Deck · La sesión Wayland todavía no está disponible." >&2
exit 1
