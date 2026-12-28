import QtQuick

QtObject {
    id: feed
    property var snapshot: ({})
    property bool available: false
    property bool showing: false
    property bool warning: false
    property var menu: null
    property bool choosing: false
    property var previous: null
    property var ring: ({})
    readonly property bool ringVisible: expiry.running
    readonly property Timer expiry: Timer { interval: 1500 }

    function close() {
        available = false
        showing = false
        choosing = false
        warning = false
        previous = null
        expiry.stop()
    }

    function update(message: string) {
        try {
            const data = JSON.parse(message)
            if (data.language === "es" || data.language === "en") Lang.language = data.language
            // La tableta se desconecta en cualquier ventana, tenga perfil o no.
            const alert = data.version === 1 && data.connected === true && data.hyprland === true && data.center_warning === true
            if (data.version !== 1 || !data.connected || !data.hyprland || !data.profile
                    || !Array.isArray(data.buttons) || !data.buttons.length || data.buttons.length > (data.device?.keys ?? 8)
                    || (!data.device && data.buttons.length !== 8)) {
                close()
                warning = alert
                return
            }
            available = true
            warning = alert
            choosing = Array.isArray(data.menu?.items) && data.menu.items.length > 1
            // Conservar el último menú durante la desaparición.
            if (choosing) menu = data.menu
            showing = !choosing && data.map_visible === true
            if (showing) snapshot = data

            // El mapa contiene el modo. Una reconexión o un perfil nuevo no son pulsaciones.
            const valid = (data.read_only === false || data.experimental === true) && data.total >= 2 && data.total <= (data.device?.modes ?? 4)
                && Number.isInteger(data.mode) && data.mode >= 1 && data.mode <= data.total
                && typeof data.label === "string" && data.label.length > 0
            if (showing || choosing || !valid || !previous || previous.dial !== data.dial || previous.profile !== data.profile
                    || previous.class !== data.class || previous.focus_id !== data.focus_id) {
                expiry.stop()
            } else if (previous.mode !== data.mode) {
                if (previous.center === true && data.center === false) {
                    ring = data
                    const delay = data.settings?.ring?.notification_ms
                    expiry.interval = Number.isInteger(delay) && delay > 0 ? delay : 1500
                    expiry.restart()
                } else {
                    expiry.stop()
                }
            }
            previous = valid ? data : null
        } catch (error) {
            console.warn("Wacom Deck: estado no válido")
            close()
        }
    }
}
