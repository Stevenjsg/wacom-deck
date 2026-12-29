pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Rectangle {
    id: view
    property color surface: "#121212"
    property color ink: "#bebebe"
    property color accent: "#e68e0d"
    property color danger: "#ff7676"
    readonly property color soft: Qt.alpha(ink, 0.72)
    readonly property color line: Qt.alpha(ink, 0.18)
    readonly property color raised: Qt.tint(surface, Qt.alpha(ink, 0.065))
    readonly property color contrastInk: 0.299 * accent.r + 0.587 * accent.g + 0.114 * accent.b > 0.56 ? "#111111" : "#ffffff"
    color: surface
    implicitWidth: 970
    implicitHeight: 676

    property var library: null
    property var kritaState: ({})
    signal kritaRequested(string action, var args)
    property var draft: null
    property int profileIndex: 0
    property int page: 0
    property int highlight: -1
    property bool dirty: false
    property bool creating: false
    property var windowClasses: []
    signal windowsRequested()
    signal createRequested(string source, string destination, string request)
    property int revision: 0
    property bool busy: false
    property string problem: ""
    property string message: ""
    readonly property var models: library?.catalog?.models ?? [{code:"PTH-660",keys:8,dials:1,modes:4,relative:false}]
    property int modelIndex: 0
    property int dialIndex: 0
    readonly property var tabletModel: models[modelIndex] ?? models[0]
    readonly property int keyCount: Math.min(tabletModel.keys, Object.keys(draft?.buttons ?? {}).length)
    readonly property int modeCount: Math.min(tabletModel.modes, draft?.ring?.modes?.length ?? 0)
    readonly property string dialKey: "dial" + (dialIndex+1)
    function slot(group, index) {
        return (draft?.devices?.[tabletModel.code]?.[group]?.[index] ?? index+1) - 1
    }
    function assign(group, index, value) {
        const d = JSON.parse(JSON.stringify(draft))
        if (!d.devices) d.devices = {}
        if (!d.devices[tabletModel.code]) d.devices[tabletModel.code] = {}
        const layout = d.devices[tabletModel.code]
        const list = layout[group] ?? []
        while (list.length <= index) list.push(list.length+1)
        list[index] = value+1
        layout[group] = list
        draft = d
        changed()
    }
    readonly property var pages: ["ExpressKeys", tabletModel.relative ? Lang.tr("Diales") : "Touch Ring", Lang.tr("Perfil"), Lang.tr("Ajustes globales"), Lang.tr("Prueba de lápiz"), Lang.tr("Menú radial"), Lang.tr("Zona activa")]
    // La página 5 pertenece al perfil y se muestra junto a sus controles.
    readonly property var pageOrder: [0, 1, 5, 2, 3, 6, 4]
    function profilePage(index) { return index < 3 || index === 5 }
    // Las páginas 3 y 6 editan settings.toml.
    function systemPage(index) { return index === 3 || index === 6 }
    function sameFile(a, b) { return (profilePage(a) && profilePage(b)) || (systemPage(a) && systemPage(b)) }
    // Pantallas y zona que tiene Hyprland. Lo rellena wacom-deck area --json.
    property var desk: null
    signal deskRequested()
    readonly property string areaMode: draft?.tablet?.area ?? "hyprland"
    readonly property string areaOutput: draft?.tablet?.output ?? "auto"
    function monitorNamed(output) {
        return desk?.monitors.find(m => output === "current" ? m.focused
            : output.startsWith("desc:") ? m.description.startsWith(output.slice(5).trim()) : m.name === output) ?? null
    }
    // El mismo cálculo que hace el servicio en crates/core/src/area.rs.
    readonly property var areaPlan: {
        const size = tabletModel.size ?? [224, 148]
        const full = (desk?.transform ?? 0) % 2 ? [size[1], size[0]] : size
        const plan = {full: full, zone: [0, 0, full[0], full[1]], screen: null, name: ""}
        if (!desk || !desk.monitors.length) return plan
        const chosen = areaMode !== "hyprland" && monitorNamed(areaOutput)
        const monitor = chosen || monitorNamed(desk.original.output)
        plan.name = monitor ? monitor.name : Lang.tr("Todas las pantallas")
        const edge = (i, f) => f(...desk.monitors.map(m => m.position[i] + (f === Math.max ? m.size[i] : 0)))
        plan.screen = desk.region[0] > 0 && desk.region[1] > 0 ? desk.region : monitor ? monitor.size
            : [0, 1].map(i => edge(i, Math.max) - edge(i, Math.min))
        if (areaMode === "proportional") {
            const aspect = plan.screen[0] / plan.screen[1]
            const w = Math.min(full[0], full[1] * aspect), h = Math.min(full[1], full[0] / aspect)
            plan.zone = [(full[0] - w) / 2, (full[1] - h) / 2, w, h]
        } else if (areaMode === "hyprland" && desk.original.size[0] > 0 && desk.original.size[1] > 0)
            plan.zone = desk.original.position.concat(desk.original.size)
        return plan
    }
    // Cuánto se ensancha (o se estrecha, si es negativo) un trazo en pantalla.
    readonly property int areaStretch: {
        const plan = areaPlan
        if (!plan.screen) return 0
        const ratio = plan.screen[0] / plan.screen[1] / (plan.zone[2] / plan.zone[3])
        return Math.round(100 * (ratio >= 1 ? ratio - 1 : 1 - 1 / ratio))
    }
    readonly property var menuNumbers: Object.keys(draft?.menu?.items ?? {})
    function setMenu(button, total) {
        const d = JSON.parse(JSON.stringify(draft))
        if (!button) delete d.menu
        else {
            const old = d.menu?.items ?? {}
            const items = {}
            for (let i = 1; i <= total; i++) {
                const source = old[i] ?? d.buttons[(i - 1) % Object.keys(d.buttons).length + 1]
                items[i] = {name: source.name, keys: source.keys.slice()}
            }
            d.menu = {button: button, items: items}
        }
        draft = d
        changed()
    }
    readonly property var current: library ? (systemPage(page) ? library.system : library.profiles[profileIndex]) : null
    readonly property var defaults: library?.system.data ?? ({})
    signal saveRequested(string file, string request)
    signal reloadRequested()

    function load(data, selectedFile) {
        if (data.language) Lang.language = data.language
        const previous = selectedFile || library?.profiles[profileIndex]?.file
        creating = false
        const code = library ? tabletModel.code : data.catalog?.selected
        library = data
        modelIndex = Math.max(0, models.findIndex(m => m.code === code))
        kritaState = data.krita ?? {point:data.kritaPoint}
        profileIndex = Math.max(0, data.profiles.findIndex(p => p.file === previous))
        reset()
        if (page === 2) windowsRequested()
        if (page === 6) deskRequested()
    }
    function startProfile() {
        if (dirty || busy || !library) return
        go(2)
        reset()
        creating = true
        draft = Object.assign({}, draft, {profile:{name:"", applications:[]}})
        changed()
    }
    function availableClasses(clients) {
        const used = []
        for (const profile of library.profiles)
            for (const name of profile.data.profile.applications) used.push(name.toLowerCase())
        const choices = []
        for (const client of clients) {
            const name = client.class
            if (typeof name !== "string" || !name.trim() || name.includes(",")) continue
            if (!used.includes(name.toLowerCase())) {
                used.push(name.toLowerCase())
                choices.push(name)
            }
        }
        return choices.sort()
    }
    function destination(name) {
        const base = name.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "")
            .replace(/[^a-z0-9]+/g, "-").slice(0, 100).replace(/^-|-$/g, "") || "perfil"
        let file = base + ".toml"
        let suffix = 2
        while (file === "settings.toml" || library.profiles.some(p => p.file === file))
            file = base + "-" + suffix++ + ".toml"
        return file
    }
    function reset() {
        creating = false
        draft = current ? JSON.parse(JSON.stringify(current.data)) : null
        dirty = false
        if ((page === 1 && modeCount === 0) || (page === 5 && !tabletModel.dials)) page = 0
        highlight = -1
        problem = ""
        message = ""
    }
    function changed() {
        revision++
        message = ""
        problem = ""
        dirty = creating || JSON.stringify(draft) !== JSON.stringify(current.data)
    }
    function go(index) {
        if (index < 0 || index >= pages.length || busy || (dirty && !sameFile(page, index))) return
        const switchFile = systemPage(page) !== systemPage(index)
        page = index
        scroll.contentY = 0
        highlight = -1
        if (switchFile) reset()
        if (index === 2) windowsRequested()
        if (index === 6) deskRequested()
    }
    function save() {
        if (busy || !dirty) return
        const request = JSON.stringify({original:current.original, data:draft})
        if (!creating) return saveRequested(current.file, request)
        const profile = draft.profile
        if (!profile.name.trim() || !profile.applications.length || profile.applications.some(c => !c)) {
            go(2)
            problem = Lang.tr("Escribe un nombre y al menos una clase de ventana.")
            return
        }
        createRequested(current.file, destination(profile.name), request)
    }
    readonly property var keyNames: ({
        LEFTCTRL:"Ctrl", RIGHTCTRL:"Ctrl der", LEFTSHIFT:"Shift", RIGHTSHIFT:"Shift der",
        LEFTALT:"Alt", RIGHTALT:"Alt Gr", LEFTMETA:"Super", RIGHTMETA:"Super der",
        SPACE:"Espacio", ESC:"Esc", ENTER:"Intro", PAGEUP:"Re Pág", PAGEDOWN:"Av Pág",
        BACKSPACE:"Retroceso", LEFTBRACE:"[", RIGHTBRACE:"]", MINUS:"-", EQUAL:"="
    })
    readonly property var aliases: {
        const names = {}
        for (const key in keyNames) names[key] = Lang.tr(keyNames[key])
        return names
    }
    function label(code) {
        const key = code.replace(/^KEY_/, "")
        return aliases[key] || key
    }
    function code(text) {
        const key = text.trim().toUpperCase().replace(/^KEY_/, "")
        // Se admiten los nombres de los dos idiomas.
        const same = name => name.toUpperCase() === key
        const id = Object.keys(aliases).find(k => same(aliases[k]) || same(keyNames[k]) || same(Lang.english[keyNames[k]] ?? ""))
        return key ? "KEY_" + (id || key) : ""
    }
    function setOption(section, field, value) {
        if (value === undefined) {
            if (draft[section]) delete draft[section][field]
            if (!current.data[section] && draft[section] && !Object.keys(draft[section]).length)
                delete draft[section]
        } else {
            if (!draft[section]) draft[section] = {}
            draft[section][field] = value
        }
        changed()
    }
    Shortcut { sequences: [StandardKey.Save]; onActivated: view.save() }

    component Caption: Text {
        color: view.ink
        font.pixelSize: 14
        font.family: "sans-serif"
        elide: Text.ElideRight
        textFormat: Text.PlainText
        verticalAlignment: Text.AlignVCenter
    }
    component Field: TextField {
        id: field
        property int mark: -1
        Layout.fillWidth: true
        Layout.preferredHeight: 38
        leftPadding: 12
        rightPadding: 10
        color: view.ink
        font.pixelSize: 14
        selectByMouse: true
        selectionColor: view.accent
        selectedTextColor: view.contrastInk
        placeholderTextColor: view.soft
        onActiveFocusChanged: if (activeFocus) view.highlight = mark
        background: Rectangle {
            radius: 5
            color: field.activeFocus ? view.surface : view.raised
            border.color: field.activeFocus ? view.accent : field.hovered ? view.soft : view.line
        }
    }
    component ActionButton: Button {
        id: btn
        property bool primary: false
        implicitHeight: 38
        implicitWidth: Math.max(96, contentItem.implicitWidth + 32)
        opacity: enabled ? 1 : 0.45
        contentItem: Caption {
            horizontalAlignment: Text.AlignHCenter
            text: btn.text
            color: btn.primary ? view.contrastInk : view.ink
            font.bold: btn.primary
        }
        background: Rectangle {
            radius: 5
            border.color: btn.visualFocus ? view.ink : btn.primary ? view.accent : view.line
            color: btn.primary ? view.accent : btn.hovered ? view.raised : "transparent"
            opacity: btn.down ? 0.66 : 1
        }
    }
    component ThemePicker: ComboBox {
        id: control
        palette.buttonText: view.ink
        palette.text: view.ink
        palette.windowText: view.ink
        palette.window: view.raised
        palette.base: view.raised
        palette.button: view.raised
        palette.dark: view.soft
        palette.mid: view.line
        palette.highlight: view.accent
        palette.highlightedText: view.contrastInk
        background: Rectangle {
            radius: 5
            color: view.raised
            border.color: control.visualFocus || control.down ? view.accent : view.line
        }
        // El desplegable de Qt Basic usa otro fondo para la opción resaltada.
        // Fijar ambos colores aquí mantiene el contraste al cambiar de tema.
        delegate: ItemDelegate {
            id: option
            required property int index
            required property string modelData
            width: control.width
            height: 40
            text: modelData
            highlighted: control.highlightedIndex === index
            hoverEnabled: control.hoverEnabled
            contentItem: Caption {
                text: option.text
                color: view.ink
                font.bold: control.currentIndex === option.index
            }
            background: Rectangle {
                color: option.highlighted || option.down
                    ? Qt.tint(view.raised, Qt.alpha(view.accent, 0.13)) : view.raised
                Rectangle {
                    visible: option.highlighted
                    width: 3; height: 20
                    anchors.verticalCenter: parent.verticalCenter
                    color: view.accent
                }
            }
        }
    }

    component NumberTag: Rectangle {
        id: tag
        required property int number
        readonly property bool active: view.highlight === number - 1
        implicitWidth: 34
        implicitHeight: 34
        radius: 5
        color: active ? view.accent : Qt.alpha(view.accent, 0.12)
        Caption { anchors.centerIn: parent; text: tag.number; font.bold: true; color: tag.active ? view.contrastInk : view.accent }
    }

    Rectangle {
        id: side
        width: 218
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        color: Qt.tint(view.surface, Qt.alpha(view.ink, 0.035))
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: view.line }
        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 18
            spacing: 8
            RowLayout {
                Layout.preferredHeight: 48
                spacing: 12
                Rectangle {
                    implicitWidth: 31; implicitHeight: 23; radius: 4; color: "transparent"
                    border.width: 2; border.color: view.accent
                    Rectangle { x: 10; y: 1; width: 1; height: 20; color: view.accent }
                    Rectangle { x: 4; y: 9; width: 4; height: 4; radius: 2; color: view.accent }
                }
                Caption { text: "Wacom Deck"; font.bold: true; font.pixelSize: 18 }
            }
            Caption { text: Lang.tr("APLICACIÓN"); font.letterSpacing: 1.4; font.pixelSize: 11; color: view.soft; Layout.topMargin: 20 }
            RowLayout {
                Layout.fillWidth: true
                spacing: 6
                ThemePicker {
                    id: picker
                    objectName: "profilePicker"
                    Layout.fillWidth: true
                    Layout.preferredHeight: 40
                    model: view.library ? view.library.profiles.map(p => p.data.profile.name) : []
                    currentIndex: view.profileIndex
                    displayText: view.creating ? Lang.tr("Nuevo perfil") : currentText
                    enabled: !view.dirty && !view.busy && view.profilePage(view.page)
                    onActivated: index => { view.profileIndex = index; view.reset() }
                }
                ActionButton {
                    objectName: "newProfile"
                    text: "+"
                    Accessible.name: Lang.tr("Nuevo perfil")
                    Layout.preferredWidth: 38
                    Layout.preferredHeight: 40
                    enabled: !!view.library && !view.busy && !view.dirty
                    ToolTip.visible: hovered
                    ToolTip.text: Lang.tr("Nuevo perfil a partir del seleccionado")
                    onClicked: view.startProfile()
                }
            }
            Item { Layout.preferredHeight: 8 }
            Repeater {
                model: view.pageOrder
                delegate: Button {
                    id: nav
                    required property int modelData
                    readonly property int index: modelData
                    objectName: "page" + index
                    visible: index === 5 ? view.tabletModel.dials > 0 : index !== 1 || (view.systemPage(view.page) ? view.tabletModel.dials > 0 : view.modeCount > 0)
                    readonly property bool selected: view.page === index
                    Layout.fillWidth: true
                    Layout.preferredHeight: 38
                    Layout.topMargin: index === 3 ? 14 : 0
                    enabled: !view.busy && (!view.dirty || view.page === index || view.sameFile(view.page, index))
                    opacity: enabled ? 1 : 0.5
                    onClicked: view.go(index)
                    contentItem: Caption {
                        leftPadding: 12
                        font.bold: nav.selected
                        color: nav.selected ? view.accent : view.ink
                        text: view.pages[nav.index]
                    }
                    background: Rectangle {
                        radius: 5
                        color: nav.selected ? Qt.alpha(view.accent, 0.12) : nav.hovered ? view.raised : "transparent"
                        border.color: nav.visualFocus ? view.accent : "transparent"
                        Rectangle { visible: nav.selected; width: 3; height: 21; anchors.verticalCenter: parent.verticalCenter; color: view.accent }
                    }
                }
            }
            Item { Layout.fillHeight: true }
            Rectangle {
                id: tablet
                visible: view.height >= 662
                Layout.alignment: Qt.AlignHCenter
                implicitWidth: 170; implicitHeight: 112; radius: 9
                color: view.surface; border.color: view.line
                Rectangle {
                    x: 34; y: 15; width: 121; height: 81; radius: 2
                    border.color: view.line; color: "transparent"
                    Caption { anchors.centerIn: parent; color: view.soft; text: "+" }
                }
                Repeater {
                    model: view.tabletModel.keys
                    delegate: Rectangle {
                        required property int index
                        x: view.tabletModel.relative ? 27 + Math.floor(index/4)*82 + [0,14,0,-14][index%4] : !view.tabletModel.dials ? 36 + index*28 : 11
                        y: view.tabletModel.relative ? [6,17,28,17][index%4] : !view.tabletModel.dials ? 6 : 13 + index*8 + (index >= view.tabletModel.keys/2 ? 25 : 0)
                        width: 11; height: 5; radius: 1
                        color: view.page === 0 && view.highlight === index ? view.accent : view.line
                    }
                }
                Rectangle { visible: view.tabletModel.dials === 1; x: 6; y: 46; width: 21; height: 21; radius: 11; color: "transparent"; border.color: view.page === 1 ? view.accent : view.soft }
            }
            ThemePicker {
                objectName: "tabletPicker"
                Layout.fillWidth: true
                Layout.preferredHeight: 36
                model: view.models.map(m => m.code)
                currentIndex: view.modelIndex
                enabled: !view.busy && (view.profilePage(view.page) || view.page === 6)
                Accessible.name: Lang.tr("Modelo para editar")
                onActivated: index => {
                    view.dialIndex = 0
                    view.modelIndex = index
                    view.highlight = -1
                    if ((!view.modeCount && view.page === 1) || (!view.tabletModel.dials && view.page === 5)) view.go(0)
                }
            }
        }
    }
    ColumnLayout {
        anchors.left: side.right
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: footer.top
        anchors.margins: 30
        spacing: 9
        enabled: !view.busy && view.draft !== null
        Caption { text: view.creating && view.page === 2 ? Lang.tr("Nuevo perfil") : view.pages[view.page]; font.pixelSize: 26; font.bold: true }
        Caption {
            Layout.fillWidth: true
            color: view.soft
            text: [Lang.tr("Elige una acción por número. Los nombres y atajos se comparten entre modelos."),
                view.tabletModel.relative ? Lang.tr("Cada dial conserva su modo. Un paso físico equivale a una acción.") : Lang.tr("Asigna una tecla por sentido. Un paso mayor requiere más giro."),
                view.creating ? Lang.tr("Copia de ") + view.current.data.profile.name + Lang.tr(". Revisa los atajos antes de crear el perfil.") : Lang.tr("Deja un tiempo vacío para heredar el ajuste global."),
                Lang.tr("Estos valores se aplican a todos los perfiles sin ajuste propio."),
                Lang.tr("Prueba el trazo aquí. Abre «Krita…» para aplicar la curva o configurar los botones."),
                view.tabletModel.relative ? Lang.tr("Mantén la tecla, gira un dial para elegir y suelta. El centro cancela.") : Lang.tr("Mantén la tecla, desliza el dedo por el anillo y suelta. El centro cancela."),
                Lang.tr("Elige qué parte de la tableta corresponde a la pantalla. Se aplica al guardar.")][view.page]
            wrapMode: Text.WordWrap
        }
        Flickable {
            id: scroll
            Layout.topMargin: 12
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentHeight: form.height
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            Loader {
                id: form
                focus: true
                width: parent.width - 12
                sourceComponent: !view.draft ? null : view.page === 0 ? keysPage : view.page === 1 ? ringPage : view.page === 4 ? labPage : view.page === 5 ? menuPage : view.page === 6 ? areaPage : settingsPage
            }
        }
    }
    Component {
        id: keysPage
        ColumnLayout {
            spacing: 12
            RowLayout {
                spacing: 14
                Caption { Layout.preferredWidth: 118; text: Lang.tr("Tecla   ·   Acción"); color: view.soft; font.pixelSize: 12 }
                Caption { Layout.fillWidth: true; Layout.preferredWidth: 260; text: Lang.tr("Función"); color: view.soft; font.pixelSize: 12 }
                Caption { Layout.fillWidth: true; Layout.preferredWidth: 260; text: Lang.tr("Atajo"); color: view.soft; font.pixelSize: 12 }
            }
            Repeater {
                model: view.keyCount
                delegate: RowLayout {
                    id: keyRow
                    required property int index
                    readonly property var button: view.draft?.buttons?.[view.slot("keys",index) + 1]
                    Layout.fillWidth: true
                    spacing: 14
                    NumberTag { number: keyRow.index + 1 }
                    ThemePicker {
                        objectName: "assignKey" + keyRow.index
                        Layout.preferredWidth: 70
                        model: Object.keys(view.draft?.buttons ?? {}).map((_,i) => String(i+1))
                        currentIndex: view.slot("keys",keyRow.index)
                        onActivated: i => view.assign("keys",keyRow.index,i)
                    }
                    Field {
                        objectName: "buttonName" + keyRow.index
                        mark: keyRow.index
                        Layout.preferredWidth: 260
                        text: keyRow.button?.name ?? ""
                        onTextEdited: { keyRow.button.name = text; view.changed() }
                    }
                    Field {
                        objectName: "buttonKeys" + keyRow.index
                        mark: keyRow.index
                        Layout.preferredWidth: 260
                        font.family: "monospace"
                        text: (keyRow.button?.keys ?? []).map(view.label).join(" + ")
                        onTextEdited: {
                            keyRow.button.keys = text.split("+").map(view.code)
                            view.changed()
                        }
                    }
                }
            }
        }
    }
    Component {
        id: ringPage
        ColumnLayout {
            spacing: 12
            ThemePicker {
                objectName: "dialPicker"
                visible: view.tabletModel.dials > 1
                Layout.preferredWidth: 200
                model: [Lang.tr("Dial izquierdo"),Lang.tr("Dial derecho")]
                currentIndex: view.dialIndex
                onActivated: i => {view.dialIndex=i;view.highlight=-1}
            }
            RowLayout {
                spacing: 10
                Item { implicitWidth: 114 }
                Repeater {
                    model: [Lang.tr("Función"), Lang.tr("↻  Horario"), Lang.tr("↺  Antihorario"), Lang.tr("Paso")]
                    delegate: Caption {
                        required property int index
                        required property string modelData
                        Layout.fillWidth: index < 3
                        Layout.preferredWidth: [185, 140, 140, 66][index]
                        text: modelData; color: view.soft; font.pixelSize: 12
                    }
                }
            }
            Repeater {
                model: view.modeCount
                delegate: RowLayout {
                    id: modeRow
                    required property int index
                    readonly property var mode: view.draft?.ring?.modes?.[view.slot(view.dialKey,index)]
                    spacing: 10
                    NumberTag { number: modeRow.index + 1 }
                    ThemePicker {
                        objectName: "assignMode" + modeRow.index
                        Layout.preferredWidth: 70
                        model: (view.draft?.ring?.modes ?? []).map((_,i) => String(i+1))
                        currentIndex: view.slot(view.dialKey,modeRow.index)
                        onActivated: i => view.assign(view.dialKey,modeRow.index,i)
                    }
                    Field {
                        mark: modeRow.index; Layout.preferredWidth: 185
                        text: modeRow.mode?.name ?? ""
                        onTextEdited: { modeRow.mode.name = text; view.changed() }
                    }
                    Repeater {
                        model: ["clockwise", "counterclockwise"]
                        delegate: Field {
                            required property string modelData
                            objectName: modelData + modeRow.index
                            mark: modeRow.index; Layout.preferredWidth: 140
                            text: view.label(modeRow.mode?.[modelData] ?? "")
                            onTextEdited: { modeRow.mode[modelData] = view.code(text); view.changed() }
                        }
                    }
                    Field {
                        enabled: !view.tabletModel.relative
                        objectName: "step" + modeRow.index
                        mark: modeRow.index; Layout.fillWidth: false; Layout.preferredWidth: 66
                        validator: IntValidator { bottom: 1; top: 72 }
                        text: modeRow.mode?.step ?? ""
                        onTextEdited: { modeRow.mode.step = Number(text); view.changed() }
                    }
                }
            }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: view.line; Layout.topMargin: 12 }
            RowLayout {
                spacing: 20
                RingNotice {
                    snapshot: {
                        const index = Math.max(0, view.highlight)
                        return {mode: index + 1, total: view.modeCount, revision: view.revision, device: view.tabletModel, dial:view.dialIndex+1,
                            profile: view.draft?.profile?.name, label: view.draft?.ring?.modes?.[view.slot(view.dialKey,index)]?.name}
                    }
                    surface: view.surface; ink: view.ink; accent: view.accent
                }
                Caption {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: view.soft
                    text: view.tabletModel.relative ? Lang.tr("Elige la acción de cada modo para este dial.") : Lang.tr("Selecciona un campo para ver su sector. El paso admite valores de 1 a 72.")
                }
            }
        }
    }
    Component {
        id: menuPage
        ColumnLayout {
            spacing: 12
            RowLayout {
                spacing: 14
                Caption { text: Lang.tr("Tecla que lo abre") }
                ThemePicker {
                    objectName: "menuButton"
                    Layout.fillWidth: true
                    model: [Lang.tr("Sin menú")].concat(Object.keys(view.draft?.buttons ?? {}).map(n => n + " · " + view.draft.buttons[n].name))
                    currentIndex: view.draft?.menu?.button ?? 0
                    onActivated: i => view.setMenu(i, view.menuNumbers.length || 4)
                }
                Caption { visible: !!view.draft?.menu; text: Lang.tr("Sectores") }
                ThemePicker {
                    objectName: "menuSize"
                    visible: !!view.draft?.menu
                    Layout.preferredWidth: 78
                    model: ["2", "3", "4", "5", "6", "7", "8"]
                    currentIndex: view.menuNumbers.length - 2
                    onActivated: i => view.setMenu(view.draft.menu.button, i + 2)
                }
            }
            Caption {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: view.soft
                text: view.draft?.menu ? Lang.tr("Mientras exista el menú, esta acción se sustituye en la tecla elegida. Se conserva por si lo quitas.")
                    : Lang.tr("Elige una tecla para crear un menú. Empezará con tus primeras cuatro acciones.")
            }
            RowLayout {
                visible: !!view.draft?.menu
                spacing: 20
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Repeater {
                        model: view.menuNumbers.length
                        delegate: RowLayout {
                            id: menuRow
                            required property int index
                            readonly property var item: view.draft?.menu?.items?.[index + 1]
                            spacing: 10
                            NumberTag { number: menuRow.index + 1 }
                            Field {
                                objectName: "menuName" + menuRow.index
                                mark: menuRow.index
                                Layout.preferredWidth: 130
                                text: menuRow.item?.name ?? ""
                                onTextEdited: { menuRow.item.name = text; view.changed() }
                            }
                            Field {
                                objectName: "menuKeys" + menuRow.index
                                mark: menuRow.index
                                Layout.preferredWidth: 130
                                font.family: "monospace"
                                text: (menuRow.item?.keys ?? []).map(view.label).join(" + ")
                                onTextEdited: { menuRow.item.keys = text.split("+").map(view.code); view.changed() }
                            }
                        }
                    }
                }
                Item {
                    implicitWidth: 270; implicitHeight: 270
                    Layout.alignment: Qt.AlignTop
                    Radial {
                        objectName: "menuPreview"
                        anchors.centerIn: parent
                        scale: 0.7
                        menu: ({selected: view.highlight >= 0 ? view.highlight + 1 : null, revision: view.revision,
                            items: view.menuNumbers.map(n => view.draft.menu.items[n])})
                        surface: view.surface; ink: view.ink; accent: view.accent
                        keyName: view.label
                    }
                }
            }
        }
    }
    Component {
        id: labPage
        PressureLab {
            objectName: "pressureLab"
            ink: view.ink
            accent: view.accent
            surface: view.surface
            reference: view.kritaState.point ?? null
        }
    }
    Component {
        id: settingsPage
        ColumnLayout {
            spacing: 12
            Caption { visible: view.page === 2; text: Lang.tr("Nombre del perfil") }
            Field {
                visible: view.page === 2
                focus: view.creating
                objectName: "profileName"
                placeholderText: Lang.tr("Por ejemplo, Inkscape")
                text: view.draft?.profile?.name ?? ""
                onTextEdited: { view.draft.profile.name = text; view.changed() }
            }
            Caption { visible: view.page === 2; text: Lang.tr("Clases de ventana de Hyprland, separadas por comas") }
            RowLayout {
                visible: view.page === 2
                Field {
                    objectName: "profileClasses"
                    placeholderText: Lang.tr("Por ejemplo, org.inkscape.Inkscape")
                    text: (view.draft?.profile?.applications ?? []).join(", ")
                    onTextEdited: { view.draft.profile.applications = text.split(",").map(s => s.trim()); view.changed() }
                }
                ThemePicker {
                    objectName: "windowPicker"
                    visible: view.windowClasses.length > 0
                    Layout.preferredWidth: 198
                    Layout.preferredHeight: 38
                    model: view.windowClasses
                    displayText: Lang.tr("Añadir ventana…")
                    onActivated: index => {
                        const name = view.windowClasses[index]
                        const appList = view.draft.profile.applications.filter(c => c)
                        if (appList.some(c => c.toLowerCase() === name.toLowerCase())) return
                        appList.push(name)
                        view.draft.profile.applications = appList
                        view.draft = Object.assign({}, view.draft)
                        view.changed()
                    }
                }
            }
            Rectangle { visible: view.page === 2; Layout.fillWidth: true; implicitHeight: 1; color: view.line; Layout.topMargin: 8 }
            Repeater {
                model: [["expresskeys", "hold_ms", Lang.tr("Contacto con una ExpressKey")],
                        ["ring", "hold_ms", Lang.tr("Pulsación del centro del anillo")],
                        ["bluetooth", "hold_ms", Lang.tr("Pulsación breve del centro por Bluetooth")],
                        ["ring", "notification_ms", Lang.tr("Duración del aviso del anillo")]]
                delegate: RowLayout {
                    id: timeRow
                    required property var modelData
                    readonly property string section: modelData[0]
                    readonly property string field: modelData[1]
                    Caption { Layout.fillWidth: true; text: timeRow.modelData[2] }
                    Field {
                        objectName: timeRow.section + "_" + timeRow.field
                        Layout.fillWidth: false; Layout.preferredWidth: 154
                        validator: IntValidator { bottom: 1; top: 2147483647 }
                        horizontalAlignment: TextInput.AlignRight
                        text: view.draft?.[timeRow.section]?.[timeRow.field] ?? ""
                        placeholderText: view.page === 2 ? "Global · " + view.defaults[timeRow.section][timeRow.field] : Lang.tr("Obligatorio")
                        onTextEdited: view.setOption(timeRow.section, timeRow.field, text === "" && view.page === 2 ? undefined : Number(text))
                    }
                    Caption { text: "ms"; color: view.soft }
                }
            }
            RowLayout {
                Caption { Layout.fillWidth: true; text: Lang.tr("Monitor del lápiz") }
                ThemePicker {
                    id: penOption
                    objectName: "penPicker"
                    Layout.preferredWidth: 184
                    model: view.page === 2 ? ["Global · " + (view.defaults.pen.enabled ? Lang.tr("Activo") : Lang.tr("Inactivo")), Lang.tr("Activo"), Lang.tr("Inactivo")] : [Lang.tr("Activo"), Lang.tr("Inactivo")]
                    currentIndex: view.draft?.pen?.enabled === undefined ? 0 : (view.draft.pen.enabled ? 0 : 1) + (view.page === 2 ? 1 : 0)
                    onActivated: index => view.setOption("pen", "enabled", view.page === 2 && index === 0 ? undefined : index === (view.page === 2 ? 1 : 0))
                }
            }
            Caption {
                Layout.fillWidth: true
                color: view.soft; wrapMode: Text.WordWrap
                text: Lang.tr("Esta opción solo afecta al monitor de Wacom Deck. El lápiz sigue funcionando en tus aplicaciones.")
            }
            RowLayout {
                visible: view.page === 3
                Caption { Layout.fillWidth: true; text: Lang.tr("Idioma") }
                ThemePicker {
                    objectName: "languagePicker"
                    Layout.preferredWidth: 184
                    readonly property var codes: ["auto", "es", "en"]
                    // Los idiomas se escriben siempre en su propia lengua.
                    model: [Lang.tr("Automático"), "Español", "English"]
                    currentIndex: Math.max(0, codes.indexOf(view.draft?.ui?.language ?? "auto"))
                    onActivated: index => view.setOption("ui", "language", codes[index])
                }
            }
        }
    }
    Component {
        id: areaPage
        ColumnLayout {
            spacing: 12
            RowLayout {
                spacing: 12
                Caption { Layout.fillWidth: true; text: Lang.tr("Superficie de dibujo") }
                ThemePicker {
                    objectName: "areaPicker"
                    Layout.preferredWidth: 276
                    readonly property var codes: ["hyprland", "proportional", "full"]
                    model: [Lang.tr("La que tenga Hyprland"), Lang.tr("Mantener la proporción"), Lang.tr("Usar toda la tableta")]
                    currentIndex: Math.max(0, codes.indexOf(view.areaMode))
                    onActivated: index => {
                        if (!view.draft.tablet) view.draft.tablet = {area: "hyprland", output: "auto"}
                        view.draft.tablet.area = codes[index]
                        view.draft = Object.assign({}, view.draft)
                        view.changed()
                    }
                }
            }
            RowLayout {
                spacing: 12
                enabled: view.areaMode !== "hyprland"
                opacity: enabled ? 1 : 0.5
                Caption { Layout.fillWidth: true; text: Lang.tr("Pantalla") }
                ThemePicker {
                    objectName: "outputPicker"
                    Layout.preferredWidth: 276
                    // Una pantalla guardada sigue en la lista aunque esté desconectada.
                    readonly property var codes: {
                        const names = ["auto"].concat((view.desk?.monitors ?? []).map(m => m.name))
                        return names.includes(view.areaOutput) ? names : names.concat(view.areaOutput)
                    }
                    model: codes.map((name, i) => {
                        if (!i) return Lang.tr("La asignada en Hyprland")
                        const monitor = view.monitorNamed(name)
                        return monitor ? name + "  ·  " + monitor.size.map(Math.round).join(" × ") : name + Lang.tr(" · Desconectada")
                    })
                    currentIndex: codes.indexOf(view.areaOutput)
                    onActivated: index => {
                        view.draft.tablet.output = codes[index]
                        view.draft = Object.assign({}, view.draft)
                        view.changed()
                    }
                }
            }
            Rectangle {
                id: board
                objectName: "areaBoard"
                readonly property real unit: Math.min(330 / view.areaPlan.full[0], (view.height < 640 ? 128 : 206) / view.areaPlan.full[1])
                Layout.topMargin: 8
                Layout.alignment: Qt.AlignHCenter
                implicitWidth: view.areaPlan.full[0] * unit
                implicitHeight: view.areaPlan.full[1] * unit
                radius: 5
                color: Qt.alpha(view.ink, 0.035)
                border.color: view.line
                Rectangle {
                    objectName: "areaZone"
                    x: view.areaPlan.zone[0] * board.unit; y: view.areaPlan.zone[1] * board.unit
                    width: view.areaPlan.zone[2] * board.unit; height: view.areaPlan.zone[3] * board.unit
                    radius: 3
                    color: Qt.alpha(view.accent, 0.12)
                    border.color: view.accent
                }
            }
            Caption {
                objectName: "areaSummary"
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                font.bold: true
                readonly property var plan: view.areaPlan
                text: plan.zone.slice(2).map(v => Math.round(v * 10) / 10).join(" × ") + " mm  ·  "
                    + Math.round(100 * plan.zone[2] * plan.zone[3] / plan.full[0] / plan.full[1]) + Lang.tr(" % de la tableta")
                    + (plan.name ? "  ·  " + plan.name : "")
            }
            Caption {
                objectName: "areaResult"
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                color: view.soft
                text: !view.desk ? Lang.tr("No se pudieron leer las pantallas de Hyprland.")
                    : !view.areaStretch ? Lang.tr("Los trazos conservan su forma.")
                    : (view.areaStretch > 0 ? Lang.tr("Los trazos salen más anchos: ") : Lang.tr("Los trazos salen más altos: ")) + Math.abs(view.areaStretch) + " %"
            }
            Caption {
                Layout.fillWidth: true
                Layout.topMargin: 4
                color: view.soft; wrapMode: Text.WordWrap
                text: view.areaMode === "hyprland" ? Lang.tr("Wacom Deck no cambia nada en este modo.")
                    : Lang.tr("Tu archivo de Hyprland no se edita. Con la primera opción vuelven sus valores.")
            }
        }
    }
    function kritaDone(data, action) {
        kritaState = data
        if (!action.endsWith("curve")) options.syncButtons()
        if (action.endsWith("curve") && labActions.lab) labActions.lab.control = labActions.lab.initial
        problem = ""
        message = ({"curve":Lang.tr("Curva guardada."), "undo-curve":Lang.tr("Curva anterior restaurada."),
                    "buttons":Lang.tr("Copia activada. Abre Krita para probarla."),
                    "undo-buttons":Lang.tr("Perfil anterior activado."), "read":Lang.tr("Ajustes recargados.")})[action]
    }
    Popup {
        id: options
        objectName: "kritaDialog"
        anchors.centerIn: parent
        width: Math.min(view.width - 32, 542)
        padding: 22
        modal: true
        focus: true
        closePolicy: view.busy ? Popup.NoAutoClose : Popup.CloseOnEscape
        background: Rectangle { radius: 8; color: view.surface; border.color: view.line }
        readonly property var actions: [Lang.tr("Sin asignar"), Lang.tr("Desplazar lienzo"), Lang.tr("Cuentagotas"), Lang.tr("Paleta emergente")]
        readonly property var keys: view.kritaState.buttons ?? null
        readonly property var point: labActions.lab?.control ?? [0.5, 0.5]
        function syncButtons() {
            rightClick.currentIndex = keys?.[0] ?? -1
            middleClick.currentIndex = keys?.[1] ?? -1
        }
        function apply(action, args) {
            view.kritaRequested(action, [view.kritaState.token, action].concat(args))
        }
        contentItem: ColumnLayout {
            spacing: 12
            enabled: !view.busy
            Caption { text: Lang.tr("Ajustes de Krita"); font.bold: true; font.pixelSize: 21 }
            Caption { text: Lang.tr("Cierra Krita antes de guardar o restaurar."); color: view.soft }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: view.line }
            Caption { text: Lang.tr("Presión global"); font.bold: true }
            RowLayout {
                spacing: 10
                Caption {
                    Layout.fillWidth: true
                    text: view.kritaState.point ? options.point.map(v => Math.round(v*100) + " %").join("  →  ") : Lang.tr("Solo simulación")
                }
                ActionButton {
                    objectName: "undoCurve"
                    text: Lang.tr("Deshacer")
                    enabled: !!view.kritaState.undoCurve
                    onClicked: options.apply("undo-curve", [])
                }
                ActionButton {
                    objectName: "saveCurve"
                    text: Lang.tr("Aplicar curva")
                    primary: true
                    enabled: !!view.kritaState.point && options.point.some((v,i) => v !== view.kritaState.point[i])
                    onClicked: options.apply("curve", options.point.map(String))
                }
            }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: view.line }
            Caption {
                Layout.fillWidth: true
                text: Lang.tr("Botones  ·  ") + (view.kritaState.name || Lang.tr("Sin perfil compatible"))
                font.bold: true
            }
            Caption {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: view.soft
                text: options.keys ? Lang.tr("Estos clics también afectan al ratón en el lienzo. Se activará una copia del perfil y se conservará el original.")
                                   : Lang.tr("No se reconoce el perfil de entrada o sus asignaciones.")
            }
            RowLayout {
                visible: !!options.keys
                spacing: 12
                ColumnLayout {
                    Layout.fillWidth: true
                    Caption { text: Lang.tr("Clic derecho") }
                    ThemePicker { id: rightClick; objectName: "rightClick"; Layout.fillWidth: true; model: options.actions }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    Caption { text: Lang.tr("Clic central") }
                    ThemePicker { id: middleClick; objectName: "middleClick"; Layout.fillWidth: true; model: options.actions }
                }
            }
            RowLayout {
                Item { Layout.fillWidth: true }
                ActionButton {
                    objectName: "undoButtons"
                    text: Lang.tr("Deshacer")
                    enabled: !!view.kritaState.undoButtons
                    onClicked: options.apply("undo-buttons", [])
                }
                ActionButton {
                    objectName: "saveButtons"
                    text: Lang.tr("Crear y activar copia")
                    primary: true
                    enabled: !!options.keys && (rightClick.currentIndex !== options.keys[0] || middleClick.currentIndex !== options.keys[1])
                    onClicked: options.apply("buttons", [String(rightClick.currentIndex), String(middleClick.currentIndex)])
                }
            }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: view.line }
            RowLayout {
                Caption {
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    maximumLineCount: 3
                    font.pixelSize: 13
                    color: view.problem ? view.danger : view.soft
                    text: view.problem || view.message || (view.busy ? Lang.tr("Actualizando…") : view.kritaState.token ? "" : Lang.tr("No se encontró un kritarc compatible."))
                }
                ActionButton { text: Lang.tr("Recargar"); onClicked: view.kritaRequested("read", []) }
                ActionButton { objectName: "closeKrita"; text: Lang.tr("Cerrar"); onClicked: options.close() }
            }
        }
        onClosed: { view.problem = ""; view.message = "" }
    }
    Rectangle {
        id: footer
        anchors.left: side.right; anchors.right: parent.right; anchors.bottom: parent.bottom
        height: 80
        color: view.surface
        Rectangle { width: parent.width; height: 1; color: view.line }
        RowLayout {
            anchors.fill: parent; anchors.leftMargin: 30; anchors.rightMargin: 30
            id: labActions
            visible: view.page === 4
            readonly property PressureLab lab: form.item as PressureLab
            enabled: !!lab && !view.busy
            spacing: 10
            ActionButton { objectName: "linear"; text: Lang.tr("Lineal"); onClicked: labActions.lab.control = [0.5, 0.5] }
            ActionButton {
                objectName: "restoreReference"
                text: Lang.tr("Referencia")
                onClicked: labActions.lab.control = labActions.lab.initial
            }
            Item { Layout.fillWidth: true }
            ActionButton { objectName: "clearPaper"; text: Lang.tr("Borrar trazos"); onClicked: labActions.lab.clear() }
            ActionButton {
                objectName: "openKrita"
                text: "Krita…"
                primary: true
                onClicked: {
                    view.problem = ""
                    view.message = ""
                    options.syncButtons()
                    options.open()
                }
            }
        }
        RowLayout {
            anchors.fill: parent; anchors.leftMargin: 30; anchors.rightMargin: 30
            visible: view.page !== 4
            spacing: 12
            Caption {
                objectName: "editorStatus"
                Layout.fillWidth: true
                text: view.problem || view.message || (view.busy ? Lang.tr("Cargando…") : view.creating ? Lang.tr("Nuevo perfil · Sin guardar") : view.dirty ? Lang.tr("Cambios sin guardar") : view.current?.file ?? "")
                wrapMode: Text.Wrap
                maximumLineCount: 3
                font.pixelSize: 13
                color: view.problem ? view.danger : view.soft
                ToolTip.visible: statusHover.hovered && truncated
                ToolTip.text: text
                HoverHandler { id: statusHover }
            }
            ActionButton {
                objectName: "resetButton"
                text: view.dirty ? Lang.tr("Descartar") : Lang.tr("Recargar")
                enabled: !view.busy
                onClicked: if (view.dirty) view.reset(); else view.reloadRequested()
            }
            ActionButton {
                objectName: "saveButton"
                text: view.creating ? Lang.tr("Crear perfil") : Lang.tr("Guardar")
                enabled: view.dirty && !view.busy
                primary: true
                onClicked: view.save()
            }
        }
    }
}
