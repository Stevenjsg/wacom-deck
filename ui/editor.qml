import QtQuick
import QtQuick.Controls.Basic
import Quickshell
import Quickshell.Io

ShellRoot {
    id: root
    readonly property string cli: Quickshell.env("WACOM_DECK_CLI") || Quickshell.env("HOME") + "/.local/bin/wacom-deck"
    readonly property string current: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/omarchy/current"
    property bool saved: false
    Component.onCompleted: Lang.language = Quickshell.env("WACOM_DECK_LANG") || Lang.language
    property string newFile: ""
    Process {
        id: windows
        command: ["hyprctl", "-j", "clients"]
        stdout: StdioCollector { id: clients }
        stderr: StdioCollector {}
        onExited: code => {
            try {
                editor.windowClasses = code === 0 ? editor.availableClasses(JSON.parse(clients.text)) : []
            } catch (error) {
                editor.windowClasses = []
            }
        }
    }
    Process {
        id: area
        command: [root.cli, "area", "--json"]
        stdout: StdioCollector { id: desk }
        stderr: StdioCollector {}
        onExited: code => {
            try {
                editor.desk = code === 0 ? JSON.parse(desk.text) : null
            } catch (error) {
                editor.desk = null
            }
        }
    }
    Process {
        id: reader
        command: [root.cli, "edit", "--read"]
        stdout: StdioCollector { id: data }
        stderr: StdioCollector { id: loadError }
        onExited: code => {
            editor.busy = false
            if (code !== 0) {
                editor.problem = loadError.text.trim() || Lang.tr("No se pudieron leer los perfiles.")
                return
            }
            try {
                editor.load(JSON.parse(data.text), root.newFile)
                if (root.saved) editor.message = root.newFile ? Lang.tr("Perfil creado · ") + root.newFile : Lang.tr("Cambios guardados")
                root.newFile = ""
            } catch (error) {
                editor.problem = Lang.tr("Error al cargar los perfiles. ") + error
            }
            root.saved = false
        }
    }
    Process {
        id: writer
        property string request
        function submit(source, content, destination) {
            editor.busy = true
            root.newFile = destination
            command = destination ? [root.cli, "edit", "--create", source, destination] : [root.cli, "edit", "--save", source]
            request = content
            stdinEnabled = true
            running = true
        }
        stdout: StdioCollector { id: backup }
        stderr: StdioCollector { id: saveError }
        onStarted: { write(request + "\n"); stdinEnabled = false }
        onExited: code => {
            if (code !== 0) {
                root.newFile = ""
                editor.problem = saveError.text.trim() || Lang.tr("No se pudo guardar.")
                editor.busy = false
            } else {
                root.saved = true
                reader.running = true
            }
        }
    }
    Process {
        id: krita
        property string action
        stdout: StdioCollector { id: kritaData }
        stderr: StdioCollector { id: kritaError }
        onExited: code => {
            editor.busy = false
            if (code !== 0) {
                editor.problem = kritaError.text.trim() || Lang.tr("No se pudo actualizar Krita.")
                return
            }
            try {
                editor.kritaDone(JSON.parse(kritaData.text), action)
            } catch (error) {
                editor.problem = Lang.tr("No se pudo leer el resultado. Recarga los ajustes.")
            }
        }
    }
    FileView {
        path: root.current + "/theme.generation"
        printErrors: false
        watchChanges: true
        onFileChanged: { reload(); colors.reload() }
    }
    FileView {
        id: colors
        path: root.current + "/theme/colors.toml"
        printErrors: false
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            for (const line of text().split("\n")) {
                const match = line.match(/^\s*(background|foreground|accent|red)\s*=\s*["']?(#[a-fA-F0-9]{6})/)
                if (!match) continue
                if (match[1] === "background") editor.surface = match[2]
                if (match[1] === "foreground") editor.ink = match[2]
                if (match[1] === "accent") editor.accent = match[2]
                if (match[1] === "red") editor.danger = match[2]
            }
        }
    }
    ApplicationWindow {
        id: window
        title: Lang.tr("Wacom Deck · Editor de perfiles")
        width: Math.min(970, Screen.desktopAvailableWidth)
        height: Math.min(676, Screen.desktopAvailableHeight)
        minimumWidth: 810; minimumHeight: 540
        visible: true
        onClosing: event => {
            if (editor.dirty || editor.busy) {
                event.accepted = false
                if (!editor.busy) confirm.open()
            } else Qt.quit()
        }
        EditorView {
            id: editor
            anchors.fill: parent
            Component.onCompleted: reloadRequested()
            onReloadRequested: { busy = true; reader.running = true }
            onKritaRequested: (action, args) => {
                editor.busy = true
                editor.problem = ""
                editor.message = ""
                krita.action = action
                krita.command = [root.cli, "edit", "--krita"].concat(args)
                krita.running = true
            }
            onWindowsRequested: windows.running = true
            onDeskRequested: area.running = true
            onCreateRequested: (source, destination, content) => writer.submit(source, content, destination)
            onSaveRequested: (file, content) => writer.submit(file, content, "")
        }
        Dialog {
            id: confirm
            anchors.centerIn: parent
            title: Lang.tr("¿Descartar los cambios sin guardar?")
            modal: true
            standardButtons: Dialog.Discard | Dialog.Cancel
            onDiscarded: Qt.quit()
        }
    }
}
