pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io

ShellRoot {
    Feed { id: model }
    LazyLoader {
        active: model.available && Quickshell.screens.length > 0
        component: Component { Overlay { feed: model } }
    }
    Socket {
        id: socket
        path: Quickshell.env("XDG_RUNTIME_DIR") + "/wacom-deck.sock"
        parser: SplitParser {
            onRead: data => model.update(data)
        }
        onConnectionStateChanged: {
            if (!connected) model.close()
        }
        Component.onCompleted: connected = true
    }
    Timer {
        interval: 2000
        running: !socket.connected
        repeat: true
        onTriggered: socket.connected = true
    }
}
