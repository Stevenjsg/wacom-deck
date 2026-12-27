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
    readonly property var pages: ["ExpressKeys", "Touch Ring", "Perfil", "Ajustes globales", "Prueba de lápiz"]
    readonly property var current: library ? (page === 3 ? library.system : library.profiles[profileIndex]) : null
    readonly property var defaults: library?.system.data ?? ({})
    signal saveRequested(string file, string request)
    signal reloadRequested()

    function load(data, selectedFile) {
        const previous = selectedFile || library?.profiles[profileIndex]?.file
        creating = false
        library = data
        kritaState = data.krita ?? {point:data.kritaPoint}
        profileIndex = Math.max(0, data.profiles.findIndex(p => p.file === previous))
        reset()
        if (page === 2) windowsRequested()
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
        if (index < 0 || index >= pages.length || busy || (dirty && (page >= 3 || index >= 3))) return
        const switchFile = (page === 3) !== (index === 3)
        page = index
        scroll.contentY = 0
        highlight = -1
        if (switchFile) reset()
        if (index === 2) windowsRequested()
    }
    function save() {
        if (busy || !dirty) return
        const request = JSON.stringify({original:current.original, data:draft})
        if (!creating) return saveRequested(current.file, request)
        const profile = draft.profile
        if (!profile.name.trim() || !profile.applications.length || profile.applications.some(c => !c)) {
            go(2)
            problem = "Escribe un nombre y al menos una clase de ventana."
            return
        }
        createRequested(current.file, destination(profile.name), request)
    }
    readonly property var aliases: ({
        LEFTCTRL:"Ctrl", RIGHTCTRL:"Ctrl der", LEFTSHIFT:"Shift", RIGHTSHIFT:"Shift der",
        LEFTALT:"Alt", RIGHTALT:"Alt Gr", LEFTMETA:"Super", RIGHTMETA:"Super der",
        SPACE:"Espacio", ESC:"Esc", ENTER:"Intro", PAGEUP:"Re Pág", PAGEDOWN:"Av Pág",
        BACKSPACE:"Retroceso", LEFTBRACE:"[", RIGHTBRACE:"]", MINUS:"-", EQUAL:"="
    })
    function label(code) {
        const key = code.replace(/^KEY_/, "")
        return aliases[key] || key
    }
    function code(text) {
        const key = text.trim().toUpperCase().replace(/^KEY_/, "")
        const id = Object.keys(aliases).find(k => aliases[k].toUpperCase() === key)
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
            Caption { text: "APLICACIÓN"; font.letterSpacing: 1.4; font.pixelSize: 11; color: view.soft; Layout.topMargin: 20 }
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
                    displayText: view.creating ? "Nuevo perfil" : currentText
                    enabled: !view.dirty && !view.busy && view.page < 3
                    onActivated: index => { view.profileIndex = index; view.reset() }
                }
                ActionButton {
                    objectName: "newProfile"
                    text: "+"
                    Accessible.name: "Nuevo perfil"
                    Layout.preferredWidth: 38
                    Layout.preferredHeight: 40
                    enabled: !!view.library && !view.busy && !view.dirty
                    ToolTip.visible: hovered
                    ToolTip.text: "Nuevo perfil a partir del seleccionado"
                    onClicked: view.startProfile()
                }
            }
            Item { Layout.preferredHeight: 8 }
            Repeater {
                model: view.pages
                delegate: Button {
                    id: nav
                    required property int index
                    required property string modelData
                    objectName: "page" + index
                    readonly property bool selected: view.page === index
                    Layout.fillWidth: true
                    Layout.preferredHeight: 43
                    Layout.topMargin: index === 3 ? 14 : 0
                    enabled: !view.busy && (!view.dirty || view.page === index || (view.page < 3 && index < 3))
                    opacity: enabled ? 1 : 0.5
                    onClicked: view.go(index)
                    contentItem: Caption {
                        leftPadding: 12
                        font.bold: nav.selected
                        color: nav.selected ? view.accent : view.ink
                        text: nav.modelData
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
                visible: view.height >= 604
                Layout.alignment: Qt.AlignHCenter
                implicitWidth: 170; implicitHeight: 112; radius: 9
                color: view.surface; border.color: view.line
                Rectangle {
                    x: 34; y: 15; width: 121; height: 81; radius: 2
                    border.color: view.line; color: "transparent"
                    Caption { anchors.centerIn: parent; color: view.soft; text: "+" }
                }
                Repeater {
                    model: 8
                    delegate: Rectangle {
                        required property int index
                        x: 11; y: 13 + index * 8 + (index >= 4 ? 25 : 0)
                        width: 11; height: 5; radius: 1
                        color: view.page === 0 && view.highlight === index ? view.accent : view.line
                    }
                }
                Rectangle { x: 6; y: 46; width: 21; height: 21; radius: 11; color: "transparent"; border.color: view.page === 1 ? view.accent : view.soft }
            }
            Caption { Layout.alignment: Qt.AlignHCenter; text: "Intuos Pro M   ·   PTH-660"; color: view.soft; font.pixelSize: 12 }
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
        Caption { text: view.creating && view.page === 2 ? "Nuevo perfil" : view.pages[view.page]; font.pixelSize: 26; font.bold: true }
        Caption {
            Layout.fillWidth: true
            color: view.soft
            text: ["Escribe los atajos con + entre las teclas. Por ejemplo, Ctrl + Z.",
                "Asigna una tecla por sentido. Un paso mayor requiere más giro.",
                view.creating ? "Copia de " + view.current.data.profile.name + ". Revisa los atajos antes de crear el perfil." : "Deja un tiempo vacío para heredar el ajuste global.",
                "Estos valores se aplican a todos los perfiles sin ajuste propio.",
                "Prueba el trazo aquí. Abre «Krita…» para aplicar la curva o configurar los botones."][view.page]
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
                sourceComponent: !view.draft ? null : view.page === 0 ? keysPage : view.page === 1 ? ringPage : view.page === 4 ? labPage : settingsPage
            }
        }
    }
    Component {
        id: keysPage
        ColumnLayout {
            spacing: 12
            RowLayout {
                spacing: 14
                Caption { Layout.preferredWidth: 34; text: "N.º"; color: view.soft; font.pixelSize: 12 }
                Caption { Layout.fillWidth: true; Layout.preferredWidth: 260; text: "Función"; color: view.soft; font.pixelSize: 12 }
                Caption { Layout.fillWidth: true; Layout.preferredWidth: 260; text: "Atajo"; color: view.soft; font.pixelSize: 12 }
            }
            Repeater {
                model: 8
                delegate: RowLayout {
                    id: keyRow
                    required property int index
                    readonly property var button: view.draft?.buttons?.[index + 1]
                    Layout.fillWidth: true
                    spacing: 14
                    NumberTag { number: keyRow.index + 1 }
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
            RowLayout {
                spacing: 10
                Item { implicitWidth: 34 }
                Repeater {
                    model: ["Función", "↻  Horario", "↺  Antihorario", "Paso"]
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
                model: 4
                delegate: RowLayout {
                    id: modeRow
                    required property int index
                    readonly property var mode: view.draft?.ring?.modes?.[index]
                    spacing: 10
                    NumberTag { number: modeRow.index + 1 }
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
                        return {mode: index + 1, total: 4, revision: view.revision,
                            profile: view.draft?.profile?.name, label: view.draft?.ring?.modes?.[index]?.name}
                    }
                    surface: view.surface; ink: view.ink; accent: view.accent
                }
                Caption {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: view.soft
                    text: "Selecciona un campo para ver su cuadrante. El paso admite valores de 1 a 72."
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
            Caption { visible: view.page === 2; text: "Nombre del perfil" }
            Field {
                visible: view.page === 2
                focus: view.creating
                objectName: "profileName"
                placeholderText: "Por ejemplo, Inkscape"
                text: view.draft?.profile?.name ?? ""
                onTextEdited: { view.draft.profile.name = text; view.changed() }
            }
            Caption { visible: view.page === 2; text: "Clases de ventana de Hyprland, separadas por comas" }
            RowLayout {
                visible: view.page === 2
                Field {
                    objectName: "profileClasses"
                    placeholderText: "Por ejemplo, org.inkscape.Inkscape"
                    text: (view.draft?.profile?.applications ?? []).join(", ")
                    onTextEdited: { view.draft.profile.applications = text.split(",").map(s => s.trim()); view.changed() }
                }
                ThemePicker {
                    objectName: "windowPicker"
                    visible: view.windowClasses.length > 0
                    Layout.preferredWidth: 198
                    Layout.preferredHeight: 38
                    model: view.windowClasses
                    displayText: "Añadir ventana…"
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
                model: [["expresskeys", "hold_ms", "Contacto con una ExpressKey"],
                        ["ring", "hold_ms", "Pulsación del centro del anillo"],
                        ["ring", "notification_ms", "Duración del aviso del anillo"]]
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
                        placeholderText: view.page === 2 ? "Global · " + view.defaults[timeRow.section][timeRow.field] : "Obligatorio"
                        onTextEdited: view.setOption(timeRow.section, timeRow.field, text === "" && view.page === 2 ? undefined : Number(text))
                    }
                    Caption { text: "ms"; color: view.soft }
                }
            }
            RowLayout {
                Caption { Layout.fillWidth: true; text: "Monitor del lápiz" }
                ThemePicker {
                    id: penOption
                    objectName: "penPicker"
                    Layout.preferredWidth: 184
                    model: view.page === 2 ? ["Global · " + (view.defaults.pen.enabled ? "Activo" : "Inactivo"), "Activo", "Inactivo"] : ["Activo", "Inactivo"]
                    currentIndex: view.draft?.pen?.enabled === undefined ? 0 : (view.draft.pen.enabled ? 0 : 1) + (view.page === 2 ? 1 : 0)
                    onActivated: index => view.setOption("pen", "enabled", view.page === 2 && index === 0 ? undefined : index === (view.page === 2 ? 1 : 0))
                }
            }
            Caption {
                Layout.fillWidth: true
                color: view.soft; wrapMode: Text.WordWrap
                text: "Esta opción solo afecta al monitor de Wacom Deck. El lápiz sigue funcionando en tus aplicaciones."
            }
        }
    }
    function kritaDone(data, action) {
        kritaState = data
        if (!action.endsWith("curve")) options.syncButtons()
        if (action.endsWith("curve") && labActions.lab) labActions.lab.control = labActions.lab.initial
        problem = ""
        message = ({"curve":"Curva guardada.", "undo-curve":"Curva anterior restaurada.",
                    "buttons":"Copia activada. Abre Krita para probarla.",
                    "undo-buttons":"Perfil anterior activado.", "read":"Ajustes recargados."})[action]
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
        readonly property var actions: ["Sin asignar", "Desplazar lienzo", "Cuentagotas", "Paleta emergente"]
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
            Caption { text: "Ajustes de Krita"; font.bold: true; font.pixelSize: 21 }
            Caption { text: "Cierra Krita antes de guardar o restaurar."; color: view.soft }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: view.line }
            Caption { text: "Presión global"; font.bold: true }
            RowLayout {
                spacing: 10
                Caption {
                    Layout.fillWidth: true
                    text: view.kritaState.point ? options.point.map(v => Math.round(v*100) + " %").join("  →  ") : "Solo simulación"
                }
                ActionButton {
                    objectName: "undoCurve"
                    text: "Deshacer"
                    enabled: !!view.kritaState.undoCurve
                    onClicked: options.apply("undo-curve", [])
                }
                ActionButton {
                    objectName: "saveCurve"
                    text: "Aplicar curva"
                    primary: true
                    enabled: !!view.kritaState.point && options.point.some((v,i) => v !== view.kritaState.point[i])
                    onClicked: options.apply("curve", options.point.map(String))
                }
            }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: view.line }
            Caption {
                Layout.fillWidth: true
                text: "Botones  ·  " + (view.kritaState.name || "Sin perfil compatible")
                font.bold: true
            }
            Caption {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: view.soft
                text: options.keys ? "Estos clics también afectan al ratón en el lienzo. Se activará una copia del perfil y se conservará el original."
                                   : "No se reconoce el perfil de entrada o sus asignaciones."
            }
            RowLayout {
                visible: !!options.keys
                spacing: 12
                ColumnLayout {
                    Layout.fillWidth: true
                    Caption { text: "Clic derecho" }
                    ThemePicker { id: rightClick; objectName: "rightClick"; Layout.fillWidth: true; model: options.actions }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    Caption { text: "Clic central" }
                    ThemePicker { id: middleClick; objectName: "middleClick"; Layout.fillWidth: true; model: options.actions }
                }
            }
            RowLayout {
                Item { Layout.fillWidth: true }
                ActionButton {
                    objectName: "undoButtons"
                    text: "Deshacer"
                    enabled: !!view.kritaState.undoButtons
                    onClicked: options.apply("undo-buttons", [])
                }
                ActionButton {
                    objectName: "saveButtons"
                    text: "Crear y activar copia"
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
                    text: view.problem || view.message || (view.busy ? "Actualizando…" : view.kritaState.token ? "" : "No se encontró un kritarc compatible.")
                }
                ActionButton { text: "Recargar"; onClicked: view.kritaRequested("read", []) }
                ActionButton { objectName: "closeKrita"; text: "Cerrar"; onClicked: options.close() }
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
            ActionButton { objectName: "linear"; text: "Lineal"; onClicked: labActions.lab.control = [0.5, 0.5] }
            ActionButton {
                objectName: "restoreReference"
                text: "Referencia"
                onClicked: labActions.lab.control = labActions.lab.initial
            }
            Item { Layout.fillWidth: true }
            ActionButton { objectName: "clearPaper"; text: "Borrar trazos"; onClicked: labActions.lab.clear() }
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
                text: view.problem || view.message || (view.busy ? "Cargando…" : view.creating ? "Nuevo perfil · Sin guardar" : view.dirty ? "Cambios sin guardar" : view.current?.file ?? "")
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
                text: view.dirty ? "Descartar" : "Recargar"
                enabled: !view.busy
                onClicked: if (view.dirty) view.reset(); else view.reloadRequested()
            }
            ActionButton {
                objectName: "saveButton"
                text: view.creating ? "Crear perfil" : "Guardar"
                enabled: view.dirty && !view.busy
                primary: true
                onClicked: view.save()
            }
        }
    }
}
