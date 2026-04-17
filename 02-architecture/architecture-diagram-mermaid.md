# Mermaid 架构图（汇报版）

```mermaid
flowchart TD
    U[UX Shell\nLock Screen\nHome Shell\nLive Tiles\nApp Grid\nNotification Center\nControl Center\nTask Switcher\nSettings UI]

    H[Host OS Core\nSession Manager\nWindow/Scene Coordinator\nGesture Router\nMotion Engine\nTile Engine\nTheme Engine\nNotification Service\nPermission Center\nFile/Share/Clipboard\nSearch Index\nOTA Service]

    I[Integration Layer\nApp Launch Bridge\nMetadata Bridge\nNotification Bridge\nPermission Mapping\nFile Picker Bridge\nShare Bridge\nSurface Embedding\nInput/IME Bridge\nAudio Focus Bridge\nSensor Bridge]

    A[Android Compatibility Runtime\nART\nActivity Manager\nPackage Manager\nAndroid APIs\nBinder/JNI\nAPK Installer\nApp Data Container]

    P[Platform Layer\nLinux Kernel\nDisplay/Input/Audio/Camera/Sensors\nSecurity Isolation\nBoot/Recovery/OTA]

    U --> H
    H --> I
    I --> A
    A --> P
    H --> P
```
