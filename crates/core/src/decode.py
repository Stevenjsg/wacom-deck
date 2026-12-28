"""Adaptador temporal de TOML. Cada línea representa un grupo de valores tipados."""
import os
import sys
import tomllib

EN = os.environ.get("WACOM_DECK_LANG") == "en"


def tr(es, en):
    return en if EN else es


def table(obj, fields, path, optional=()):
    if not isinstance(obj, dict):
        raise ValueError(tr(f"{path} debe ser una tabla", f"{path} must be a table"))
    missing = set(fields) - obj.keys()
    extra = obj.keys() - set(fields) - set(optional)
    if missing:
        raise ValueError(f"{path}: {tr('faltan', 'missing')} {', '.join(sorted(missing))}")
    if extra:
        raise ValueError(f"{path}: {tr('campos desconocidos', 'unknown fields')} {', '.join(sorted(extra))}")


def array(items, path):
    if not isinstance(items, list):
        raise ValueError(tr(f"{path} debe ser una lista", f"{path} must be a list"))
    return items


def emit(path, value, kind=str):
    if type(value) is not kind:
        raise ValueError(tr(f"{path}: tipo incorrecto", f"{path}: wrong type"))
    if isinstance(value, str) and not value.isprintable():
        raise ValueError(tr(f"{path}: texto vacío o con caracteres de control", f"{path}: empty text or control characters"))
    print(value)


def strings(path, items):
    items = array(items, path)
    print(len(items))
    for value in items:
        emit(path, value)


def settings(doc, profile=False):
    keys = doc.get("expresskeys", {})
    ring = doc.get("ring", {})
    bluetooth = doc.get("bluetooth", {})
    pen = doc.get("pen", {})
    table(keys, (), "expresskeys", ("hold_ms",))
    table(ring, ("button", "modes") if profile else (), "ring", ("hold_ms", "notification_ms"))
    table(bluetooth, (), "bluetooth", ("hold_ms",))
    table(pen, (), "pen", ("enabled",))
    for section, values, field in (("expresskeys", keys, "hold_ms"),
                                   ("ring", ring, "hold_ms"),
                                   ("ring", ring, "notification_ms"),
                                   ("bluetooth", bluetooth, "hold_ms"),
                                   ("pen", pen, "enabled")):
        if field in values:
            emit(f"{section}.{field}", values[field], bool if field == "enabled" else int)
        else:
            print("-")  # heredar


def decode(doc):
    table(doc, ("profile", "buttons"), "TOML", ("expresskeys", "pen", "ring", "bluetooth", "devices", "menu", "format"))
    if "format" in doc and (type(doc["format"]) is not int or doc["format"] != 2):
        raise ValueError(tr("format debe ser 2", "format must be 2"))
    if "format" not in doc and (len(doc["buttons"]) != 8 or len(doc.get("ring", {}).get("modes", [])) != 4):
        raise ValueError(tr("El perfil clásico requiere ocho botones y cuatro modos", "The classic profile needs eight buttons and four modes"))
    if doc.get("format") == 2:
        ring = doc.setdefault("ring", {})
        if not isinstance(ring, dict):
            raise ValueError(tr("ring debe ser una tabla", "ring must be a table"))
        ring.setdefault("button", "BTN_8")
        ring.setdefault("modes", [])
    settings(doc, profile=True)
    profile = doc["profile"]
    table(profile, ("name", "applications"), "profile")
    emit("profile.name", profile["name"])
    strings("profile.applications", profile["applications"])
    buttons = doc["buttons"]
    numbers = [str(n+1) for n in range(len(buttons))]
    table(buttons, numbers, "buttons")
    print(len(numbers))
    for number in numbers:
        button = buttons[number]
        path = f"buttons.{number}"
        table(button, ("name", "keys"), path)
        emit(path + ".name", button["name"])
        strings(path + ".keys", button["keys"])
    ring = doc["ring"]
    emit("ring.button", ring["button"])
    modes = array(ring["modes"], "ring.modes")
    print(len(modes))
    for i, mode in enumerate(modes):
        path = f"ring.modes[{i}]"
        table(mode, ("name", "step", "clockwise", "counterclockwise"), path)
        emit(path + ".name", mode["name"])
        emit(path + ".step", mode["step"], int)
        for key in ("clockwise", "counterclockwise"):
            emit(path + "." + key, mode[key])

    devices = doc.get("devices", {})
    if not isinstance(devices, dict):
        raise ValueError(tr("devices debe ser una tabla", "devices must be a table"))
    print(len(devices))
    for code, layout in devices.items():
        emit("devices",code)
        table(layout, (), code, ("keys", "dial1", "dial2"))
        for k in ("keys", "dial1", "dial2"):
            indexes = array(layout.get(k, []), k)
            print(len(indexes))
            for idx in indexes:
                emit(k,idx,int)

    if "menu" not in doc:
        print(0)
        return
    menu = doc["menu"]
    table(menu, ("button", "items"), "menu")
    items = menu["items"]
    if not isinstance(items, dict) or not 2 <= len(items) <= 8:
        raise ValueError(tr("menu.items admite de 2 a 8 sectores", "menu.items accepts 2 to 8 sectors"))
    numbers = [str(n+1) for n in range(len(items))]
    table(items, numbers, "menu.items")
    print(len(numbers))
    emit("menu.button", menu["button"], int)
    for number in numbers:
        path = f"menu.items.{number}"
        table(items[number], ("name", "keys"), path)
        emit(path + ".name", items[number]["name"])
        strings(path + ".keys", items[number]["keys"])


try:
    doc = tomllib.load(sys.stdin.buffer)
    if sys.argv[1] == "settings":
        table(doc, (), "settings", ("expresskeys", "ring", "bluetooth", "pen", "ui"))
        settings(doc)
        ui = doc.get("ui", {})
        table(ui, (), "ui", ("language",))
        if "language" in ui:
            emit("ui.language", ui["language"])
        else:
            print("-")
    else:
        decode(doc)
except (ValueError, OverflowError) as error:
    sys.exit(str(error))
