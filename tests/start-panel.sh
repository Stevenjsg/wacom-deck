#!/usr/bin/env bash
set -euo pipefail
export WACOM_DECK_LANG=es
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export PATH="$tmp:$PATH" XDG_RUNTIME_DIR="$tmp" WAYLAND_DISPLAY=pendiente
cat > "$tmp/systemctl" <<'STUB'
#!/usr/bin/env bash
echo WAYLAND_DISPLAY=/dev/log
STUB
cat > "$tmp/qs" <<'STUB'
#!/usr/bin/env bash
[[ $WAYLAND_DISPLAY == /dev/log && $1 == -p && $2 == */ui/shell.qml ]]
STUB
chmod +x "$tmp"/{systemctl,qs}
# Simular el tipo de archivo sin crear ni abrir sockets de sesión.
sed 's/-S "$socket"/"$socket" == \/dev\/log/' packaging/start-panel.sh > "$tmp/start"
timeout 3 bash "$tmp/start"
