#!/usr/bin/env bash
set -euo pipefail
export WACOM_DECK_LANG=es
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export PATH="$tmp:$PATH" XDG_RUNTIME_DIR="$tmp/run"
mkdir "$tmp/run" "$tmp/instalado"
cat > "$tmp/systemctl" <<'STUB'
#!/usr/bin/env bash
echo consulta >> "$XDG_RUNTIME_DIR/consultas"
echo OTRA=1
echo "WAYLAND_DISPLAY=${SESSION-}"
STUB
cat > "$tmp/qs" <<'STUB'
#!/usr/bin/env bash
echo "$WAYLAND_DISPLAY $*"
STUB
chmod +x "$tmp"/{systemctl,qs}
# Simular el tipo de archivo sin crear ni abrir sockets de sesión.
sed -e 's/-S "$socket"/-f "$socket"/' -e 's/sleep 0.25/sleep 0.01/' packaging/start-panel.sh > "$tmp/instalado/start"
touch "$tmp/run/wayland-1" "$tmp/absoluto"
start() { timeout 5 bash "$tmp/instalado/start"; }
panel="-p $tmp/instalado/ui/shell.qml"
unset WAYLAND_DISPLAY
# La sesión publica el nombre después de arrancar, relativo o absoluto.
[[ $(SESSION=wayland-1 start) == "wayland-1 $panel" ]]
[[ $(SESSION=$tmp/absoluto start) == "$tmp/absoluto $panel" ]]
[[ $(WAYLAND_DISPLAY=pendiente SESSION=wayland-1 start) == "wayland-1 $panel" ]]
# Si ya está disponible no se consulta al gestor.
rm "$tmp/run/consultas"
[[ $(WAYLAND_DISPLAY=wayland-1 SESSION=otra start) == "wayland-1 $panel" ]]
[[ ! -e $tmp/run/consultas ]]
# Sin sesión termina con error para que systemd lo reintente.
if start > "$tmp/salida" 2> "$tmp/error"; then exit 1; fi
[[ $(wc -l < "$tmp/run/consultas") == 60 && ! -s $tmp/salida ]]
grep -q 'todavía no está disponible' "$tmp/error"
if WACOM_DECK_LANG=en SESSION=ausente start 2> "$tmp/error"; then exit 1; fi
grep -q 'not available yet' "$tmp/error"
echo "Espera de Wayland, nombre relativo y absoluto, y error comprobados."
