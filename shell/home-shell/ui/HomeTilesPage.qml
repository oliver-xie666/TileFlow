import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import "components"

Item {
    id: root

    signal bridgeEvent(string eventName, string target)

    function emitBridgeEvent(eventName, target) {
        console.log("home-shell bridge event", eventName, target)
        bridgeEvent(eventName, target)
    }

    // Future contract: this property will be populated from Rust UiTileModel data.
    property var tileModels: [
        { id: "weather", title: "Weather", subtitle: "28°C · Clear", size: "M", row: 0, column: 0, accentColor: "#0ea5e9", onClickEvent: "noop", onClickTarget: "weather" },
        { id: "calendar", title: "Calendar", subtitle: "2 meetings today", size: "M", row: 0, column: 1, accentColor: "#8b5cf6", onClickEvent: "noop", onClickTarget: "calendar" },
        { id: "music", title: "Music", subtitle: "Now playing", size: "M", row: 1, column: 0, accentColor: "#22c55e", onClickEvent: "noop", onClickTarget: "music" },
        { id: "apps", title: "Apps", subtitle: "Open app grid", size: "S", row: 1, column: 1, accentColor: "#f59e0b", onClickEvent: "open-app-grid", onClickTarget: "app-grid" },
        { id: "notifications", title: "Notifications", subtitle: "3 unread · 1 important", size: "L", row: 2, column: 0, accentColor: "#ef4444", onClickEvent: "noop", onClickTarget: "notifications" },
        { id: "focus", title: "Focus", subtitle: "Prototype home dashboard layout", size: "L", row: 3, column: 0, accentColor: "#14b8a6", onClickEvent: "noop", onClickTarget: "focus" }
    ]

    GridLayout {
        anchors.fill: parent
        columns: 2
        rowSpacing: 12
        columnSpacing: 12

        Repeater {
            model: root.tileModels

            delegate: PlaceholderTile {
                required property var modelData

                Layout.columnSpan: modelData.size === "L" ? 2 : 1
                Layout.fillWidth: true
                Layout.preferredHeight: modelData.size === "L" ? 140 : 110

                tileId: modelData.id
                label: modelData.title
                subtitle: modelData.subtitle
                tileSize: modelData.size
                rowIndex: modelData.row
                columnIndex: modelData.column
                accentColor: modelData.accentColor
                onClickEvent: modelData.onClickEvent
                onClickTarget: modelData.onClickTarget
                onBridgeEvent: function(eventName, target) {
                    root.emitBridgeEvent(eventName, target)
                }
            }
        }
    }
}
