import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

Rectangle {
    id: tile
    property string tileId: "tile"
    property string label: "Tile"
    property string subtitle: ""
    property string tileSize: "M"
    property int rowIndex: 0
    property int columnIndex: 0
    property color accentColor: "#334155"
    property string onClickEvent: "noop"
    property string onClickTarget: tileId

    signal bridgeEvent(string eventName, string target)

    radius: 18
    color: "#132033"
    border.color: Qt.rgba(1, 1, 1, 0.08)
    border.width: 1

    MouseArea {
        anchors.fill: parent
        onClicked: tile.bridgeEvent(tile.onClickEvent, tile.onClickTarget)
    }

    Rectangle {
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 5
        radius: 18
        color: tile.accentColor
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 8

        Text {
            text: tile.label
            color: "#f8fafc"
            font.pixelSize: 20
            font.bold: true
        }

        Text {
            text: tile.subtitle
            color: "#94a3b8"
            font.pixelSize: 14
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }

        RowLayout {
            Layout.fillWidth: true

            Rectangle {
                Layout.alignment: Qt.AlignLeft
                width: 60
                height: 24
                radius: 12
                color: Qt.rgba(1, 1, 1, 0.06)

                Text {
                    anchors.centerIn: parent
                    text: tile.tileSize
                    color: "#cbd5e1"
                    font.pixelSize: 12
                }
            }

            Item { Layout.fillWidth: true }

            Text {
                text: "r" + tile.rowIndex + " c" + tile.columnIndex
                color: "#64748b"
                font.pixelSize: 11
            }
        }
    }
}
