import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    width: 430
    height: 900
    visible: true
    title: "TileFlow Home Shell"
    color: "#0b1220"

    property bool showAppGrid: false

    Rectangle {
        anchors.fill: parent
        color: "#0b1220"

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 24
            spacing: 18

            RowLayout {
                Layout.fillWidth: true

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 4

                    Text {
                        text: "TileFlow"
                        color: "#ffffff"
                        font.pixelSize: 30
                        font.bold: true
                    }

                    Text {
                        text: showAppGrid ? "App Grid demo" : "Home Shell demo"
                        color: "#94a3b8"
                        font.pixelSize: 15
                    }
                }

                Button {
                    text: showAppGrid ? "Home" : "Apps"
                    onClicked: showAppGrid = !showAppGrid
                }
            }

            Loader {
                Layout.fillWidth: true
                Layout.fillHeight: true
                source: showAppGrid ? "../app-grid/ui/AppGrid.qml" : "HomeTilesPage.qml"
            }
        }
    }
}
