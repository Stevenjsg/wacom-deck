#!/usr/bin/env bash
# Comprobar que ningún texto se quede sin traducir y el idioma en cada proceso.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 - <<'PY'
import pathlib, re, sys
catalog = re.findall(r'^        ("(?:[^"\\]|\\.)*"): ("(?:[^"\\]|\\.)*"),?$', pathlib.Path("ui/Lang.qml").read_text(), re.M)
known = {es for es, _ in catalog}
errors = [f"repetido: {es}" for es in known if sum(es == other for other, _ in catalog) > 1]
used = set()
for path in pathlib.Path("ui").glob("*.qml"):
    if path.name == "Lang.qml":
        continue
    text = path.read_text()
    calls = set(re.findall(r'Lang\.tr\(("(?:[^"\\]|\\.)*")\)', text))
    errors += [f"{path}: sin traducir {es}" for es in calls - known]
    literals = set(re.findall(r'"(?:[^"\\\n]|\\.)*"', text))
    used |= calls | (literals & known)
    # Un texto con tildes fuera de Lang.tr casi siempre es un olvido.
    rest = re.sub(r'Lang\.tr\("(?:[^"\\]|\\.)*"\)|console\.\w+\(.*|//.*', "", text)
    errors += [f"{path}: fuera de Lang.tr {es}" for es in re.findall(r'"[^"\n]*[áéíóúñ¿][^"\n]*"', rest)
               if es not in known and es != '"Español"']
errors += [f"sin uso: {es}" for es in known - used]
# Quickshell solo reconoce los tipos que enumera qmldir.
listed = {line.split()[-1] for line in pathlib.Path("ui/qmldir").read_text().splitlines()}
types = {p.name for p in pathlib.Path("ui").glob("[A-Z]*.qml")}
errors += [f"qmldir: {name}" for name in listed ^ types]
# La documentación existe en los dos idiomas y sus enlaces locales funcionan.
def anchors(path):
    text = re.sub(r"```.*?```", "", path.read_text(), flags=re.S)
    slugs = {re.sub(r"[^\w\- ]", "", h.replace("`", "").lower()).replace(" ", "-") for h in re.findall(r"^#+ (.+)$", text, re.M)}
    return slugs | set(re.findall(r'<a id="([^"]+)"', text))
def headings(path):
    return [len(h) for h in re.findall(r"^(#+) ", re.sub(r"```.*?```", "", path.read_text(), flags=re.S), re.M)]
docs = pathlib.Path("Docs")
spanish = sorted(docs.glob("*.md")) + [pathlib.Path("README.es.md")]
pages = spanish + sorted((docs / "en").glob("*.md")) + [pathlib.Path("README.md")]
for page in pages:
    text = re.sub(r"```.*?```", "", page.read_text(), flags=re.S)
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        if "://" in link:
            continue
        file, _, anchor = link.partition("#")
        target = page.parent / file if file else page
        if not target.exists():
            errors.append(f"{page}: enlace roto {link}")
        elif anchor and anchor not in anchors(target):
            errors.append(f"{page}: sección inexistente {link}")
for page in spanish:
    other = re.search(r"^\[English\]\((.+)\)$", page.read_text(), re.M)
    if not other:
        errors.append(f"{page}: falta la versión inglesa")
        continue
    other = page.parent / other[1]
    if not re.search(r"^\[Español\]\(", other.read_text(), re.M) or headings(page) != headings(other):
        errors.append(f"{page}: las secciones no coinciden con {other}")
if errors:
    sys.exit("\n".join(sorted(errors)))
PY
cargo build --offline --locked --quiet -p wacom-deck
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME=$tmp
unset WACOM_DECK_LANG LC_ALL LC_MESSAGES
cli=target/debug/wacom-deck
settings=$tmp/wacom-deck/settings.toml
# Sin ajustes se usa el idioma de la sesión, también en los perfiles iniciales.
LANG=en_US.UTF-8 "$cli" --help | grep '^Usage: ' >/dev/null
if LANG=en_US.UTF-8 "$cli" desconocido 2>"$tmp/error"; then exit 1; fi
grep -q 'Usage: ' "$tmp/error"
LANG=es_ES.UTF-8 "$cli" --help | grep '^Uso: ' >/dev/null
LANG=en_US.UTF-8 "$cli" init | grep '^Profiles ready in ' >/dev/null
grep -q '^# Wacom Deck · Global settings' "$settings"
export LANG=en_US.UTF-8
"$cli" show krita | grep 'Brush size' >/dev/null
"$cli" edit --read | jq -e '.language=="en" and .system.data.ui.language=="auto"' >/dev/null
WACOM_DECK_MODEL=PTH-660 "$cli" preview --json | jq -e '.language=="en"' >/dev/null
# El ajuste tiene prioridad sobre la sesión, y la variable sobre ambos.
"$cli" edit --read | jq -c '.system | .data.ui.language="es"' > "$tmp/change"
"$cli" edit --save settings.toml < "$tmp/change" >/dev/null
grep -q '^language = "es"' "$settings"
"$cli" --help | grep '^Uso: ' >/dev/null
"$cli" edit --read | jq -e '.language=="es"' >/dev/null
WACOM_DECK_LANG=en "$cli" --help | grep '^Usage: ' >/dev/null
# Los errores de Rust y Python llegan en el idioma elegido.
if WACOM_DECK_LANG=en "$cli" edit --save settings.toml < "$tmp/change" 2>"$tmp/error"; then exit 1; fi
grep -q 'changed outside the editor' "$tmp/error"
echo '[otra]' >> "$settings"
if "$cli" profiles 2>"$tmp/error"; then exit 1; fi
grep -q 'campos desconocidos' "$tmp/error"
if WACOM_DECK_LANG=en "$cli" profiles 2>"$tmp/error"; then exit 1; fi
grep -q 'unknown fields' "$tmp/error"
echo "Idioma: catálogo y documentación completos, prioridad del ajuste, plantillas y errores comprobados."
