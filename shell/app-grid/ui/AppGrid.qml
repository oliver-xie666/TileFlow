import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

Item {
    id: root

    signal bridgeEvent(string eventName, string target)

    function emitBridgeEvent(eventName, target) {
        console.log("app-grid bridge event", eventName, target)
        bridgeEvent(eventName, target)
    }

    // Future contract: this property will be populated from Rust UiAppModel data.
    property var appModels: [
        { id: "app-1", packageName: "com.example.weather", label: "Weather", onClickEvent: "launch-app", onClickTarget: "com.example.weather" },
        { id: "app-2", packageName: "com.example.music", label: "Music", onClickEvent: "launch-app", onClickTarget: "com.example.music" },
        { id: "app-3", packageName: "com.example.calendar", label: "Calendar", onClickEvent: "launch-app", onClickTarget: "com.example.calendar" },
        { id: "app-4", packageName: "com.example.files", label: "Files", onClickEvent: "launch-app", onClickTarget: "com.example.files" },
        { id: "app-5", packageName: "com.example.settings", label: "Settings", onClickEvent: "launch-app", onClickTarget: "com.example.settings" }
    ]

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        Rectangle {
            Layout.fillWidth: true
            height: 48
            radius: 14
            color: "#132033"
            border.color: Qt.rgba(1, 1, 1, 0.08)
            border.width: 1

            Text {
                anchors.verticalCenter: parent.verticalCenter
                anchors.left: parent.left
                anchors.leftMargin: 16
                text: "Search apps"
                color: "#64748b"
                font.pixelSize: 16
            }
        }

        Repeater {
            model: root.appModels

            delegate: Rectangle {
                required property var modelData

                Layout.fillWidth: true
                height: 72
                radius: 16
                color: "#132033"
                border.color: Qt.rgba(1, 1, 1, 0.08)
                border.width: 1

                MouseArea {
                    anchors.fill: parent
                    onClicked: root.emitBridgeEvent(modelData.onClickEvent, modelData.onClickTarget)
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 14
                    spacing: 14

                    Rectangle {
                        width: 42
                        height: 42
                        radius: 14
                        color: "#1e293b"

                        Text {
                            anchors.centerIn: parent
                            text: modelData.label.charAt(0)
                            color: "#e2e8f0"
                            font.pixelSize: 18
                            font.bold: true
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        Text {
                            text: modelData.label
                            color: "#f8fafc"
                            font.pixelSize: 18
                            font.bold: true
                        }

                        Text {
                            text: modelData.packageName
                            color: "#94a3b8"
                            font.pixelSize: 13
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }

                    Button {
                        text: "Open"
                        onClicked: root.emitBridgeEvent(modelData.onClickEvent, modelData.onClickTarget)
                    }
                }
            }
        }
    }
}
