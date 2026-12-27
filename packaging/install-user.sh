#!/usr/bin/env bash
# Instalación local. No modifica la configuración de Hyprland ni el script de Krita.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( $# > 1 )) || [[ -n ${1:-} && $1 != --files-only ]]; then
    echo "Uso: $0 [--files-only]" >&2
    exit 2
fi
if (( EUID == 0 )); then
    echo "Ejecuta este instalador como usuario, sin sudo." >&2
    exit 1
fi
config="${XDG_CONFIG_HOME:-$HOME/.config}"

units="$config/systemd/user"
command -v qs >/dev/null || { echo "Falta Quickshell (qs)" >&2; exit 1; }
cargo build --offline --locked --release --workspace
install -d "$HOME/.local/bin" "$units"
for binary in wacom-deck wacom-deckd; do
    install -m 0755 "target/release/$binary" "$HOME/.local/bin/$binary"
done
"$HOME/.local/bin/wacom-deck" init
install -d "$HOME/.local/share/wacom-deck/ui"
install -m 0755 packaging/{switch-output,start-panel}.sh "$HOME/.local/share/wacom-deck/"
install -m 0644 ui/*.qml "$HOME/.local/share/wacom-deck/ui/"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm0644 packaging/wacom-deck.desktop "$data/applications/wacom-deck.desktop"
install -Dm0644 packaging/wacom-deck.svg "$data/icons/hicolor/scalable/apps/wacom-deck.svg"
install -m 0644 packaging/systemd/wacom-deck{,-panel}.service "$units/"
if [[ ${1:-} == --files-only ]]; then exit 0; fi
systemctl --user --root=/ --no-reload enable wacom-deck.service wacom-deck-panel.service
systemctl --user daemon-reload
systemctl --user restart wacom-deck.service wacom-deck-panel.service
