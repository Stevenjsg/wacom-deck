#!/usr/bin/env bash
# Instalación local. No modifica la configuración de Hyprland ni el script de Krita.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( EUID == 0 )); then
    echo "Ejecuta este instalador como usuario, sin sudo." >&2
    exit 1
fi
config="${XDG_CONFIG_HOME:-$HOME/.config}"
profiles="$config/wacom-deck/profiles"
units="$config/systemd/user"
command -v qs >/dev/null || { echo "Falta Quickshell (qs)" >&2; exit 1; }
cargo build --offline --locked --release --workspace
install -d "$HOME/.local/bin" "$profiles" "$units"
for binary in wacom-deck wacom-deckd; do
    install -m 0755 "target/release/$binary" "$HOME/.local/bin/$binary"
done
if [[ ! -e "$config/wacom-deck/settings.toml" ]]; then
    install -m 0644 packaging/settings.toml "$config/wacom-deck/settings.toml"
fi
if ! compgen -G "$profiles/*.toml" >/dev/null; then
    install -m 0644 Docs/krita.toml "$profiles/krita.toml"
fi
"$HOME/.local/bin/wacom-deck" profiles "$profiles"
install -d "$HOME/.local/share/wacom-deck/ui"
install -m 0755 packaging/switch-output.sh "$HOME/.local/share/wacom-deck/switch-output.sh"
install -m 0644 ui/*.qml "$HOME/.local/share/wacom-deck/ui/"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm0644 packaging/wacom-deck.desktop "$data/applications/wacom-deck.desktop"
install -Dm0644 packaging/wacom-deck.svg "$data/icons/hicolor/scalable/apps/wacom-deck.svg"
install -m 0644 packaging/systemd/wacom-deck{,-panel}.service "$units/"
systemctl --user --root=/ --no-reload enable wacom-deck.service wacom-deck-panel.service
systemctl --user daemon-reload
systemctl --user restart wacom-deck.service wacom-deck-panel.service
