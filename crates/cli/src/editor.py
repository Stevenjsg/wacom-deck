"""Puente de TOML y JSON. Solo propone texto, Rust valida y escribe."""
import json
import os
from pathlib import Path
import re
import sys
import tomllib


LANG = os.environ.get("WACOM_DECK_LANG", "en")


def tr(es, en):
    return en if LANG == "en" else es


def item(path):
    path = Path(path)
    text = path.read_bytes().decode() if path.exists() else ""
    return dict(file=path.name, original=text, data=tomllib.loads(text))


def patch():
    request = json.loads(sys.stdin.buffer.readline())
    text = sys.stdin.buffer.read().decode()
    if request["original"] != text:
        raise ValueError(tr("El archivo cambió fuera del editor. Recarga antes de guardar.",
                            "The file changed outside the editor. Reload before saving."))
    desired = request["data"]
    old = tomllib.loads(text)
    sections = {(): {}}

    def flatten(obj, prefix=()):
        for key, value in obj.items():
            path = prefix + (key,)
            if isinstance(value, dict):
                flatten(value, path)
            elif key == "modes":
                for i, mode in enumerate(value):
                    flatten(mode, path + (str(i),))
            else:
                sections.setdefault(prefix, {})[key] = value

    flatten(desired)
    group = ()
    mode = -1
    lines = []
    newline = "\r\n" if "\r\n" in text else "\n"

    def emit(key, value):
        return key + " = " + json.dumps(value, ensure_ascii=False)

    def finish():
        for key, value in sections.pop(group, {}).items():
            if lines and not lines[-1].endswith("\n"):
                lines.append(newline)
            lines.append(emit(key, value) + newline)

    def removed(path):
        if path[:2] == ("ring", "modes"):
            return False
        node = desired
        for part in path:
            if not isinstance(node, dict) or part not in node:
                return True
            node = node[part]
        return False

    for line in text.splitlines(keepends=True):
        header = re.match(r'^\s*\[+([\w-]+(?:\.[\w-]+)*)\]+\s*(?:#.*)?$', line)
        if header:
            finish()
            group = tuple(header[1].split("."))
            if group == ("ring", "modes"):
                mode += 1
                group += (str(mode),)
            if not removed(group):
                lines.append(line)
            continue
        match = re.match(r'^\s*(\w+)\s*=', line)
        if not match:
            lines.append(line)
            continue
        key = match[1]
        previous = old
        for part in group:
            previous = previous[int(part)] if isinstance(previous, list) else previous[part]
        values = sections.get(group, {})
        if key not in values:
            continue
        value = values.pop(key)
        if previous.get(key) == value:
            lines.append(line)
        else:
            # El comentario empieza en el primer # que deja delante TOML válido.
            # Los anteriores pertenecen a un texto entre comillas.
            suffix = ""
            for mark in re.finditer("#", line):
                try:
                    tomllib.loads(line[:mark.start()])
                except ValueError:
                    continue
                suffix = "  " + line[mark.start():].rstrip("\r\n")
                break
            lines.append(emit(key, value) + suffix + newline)
    finish()
    for path, values in sections.items():
        if values:
            lines.append(newline + "[" + ".".join(path) + "]" + newline)
            lines.extend(emit(k, v) + newline for k, v in values.items())
    result = "".join(lines)
    if tomllib.loads(result) != desired:
        raise ValueError(tr("No se pudo conservar el formato TOML. Revisa el archivo.",
                            "Could not preserve the TOML format. Check the file."))
    sys.stdout.write(result)


try:
    if sys.argv[1] == "read":
        config = item(sys.argv[3])
        config["data"] = json.loads(sys.argv[2])
        krita = json.loads(sys.argv[4])
        print(json.dumps(dict(language=LANG, system=config, krita=krita, kritaPoint=krita.get("point"),
                              catalog=json.loads(sys.argv[5]), profiles=[item(p) for p in sys.argv[6:]]), ensure_ascii=False))
    else:
        patch()
except (ValueError, KeyError, TypeError, IndexError, OSError, AttributeError) as error:
    sys.exit(str(error))
