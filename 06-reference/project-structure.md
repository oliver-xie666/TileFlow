# 项目目录结构建议

建议将仓库组织为如下结构：

```text
TileFlow/
├── README.md
├── docs/
│   ├── overview/
│   ├── architecture/
│   ├── product/
│   ├── technology/
│   ├── roadmap/
│   └── reference/
├── shell/
│   ├── home-shell/
│   ├── app-grid/
│   ├── lock-screen/
│   ├── control-center/
│   ├── notification-center/
│   └── settings-ui/
├── services/
│   ├── notification-service/
│   ├── permission-center/
│   ├── file-service/
│   ├── share-service/
│   ├── clipboard-service/
│   ├── search-index/
│   ├── session-manager/
│   └── ota-service/
├── engines/
│   ├── motion-engine/
│   ├── tile-engine/
│   ├── theme-engine/
│   └── layout-engine/
├── bridge/
│   ├── app-launch-bridge/
│   ├── notification-bridge/
│   ├── permission-bridge/
│   ├── file-picker-bridge/
│   ├── share-bridge/
│   ├── surface-embedding/
│   ├── input-bridge/
│   └── sensor-bridge/
├── runtime/
│   ├── android-runtime/
│   ├── package-manager/
│   ├── app-container/
│   └── compatibility-profiles/
├── platform/
│   ├── device/
│   ├── kernel/
│   ├── recovery/
│   ├── boot/
│   └── ota/
├── installer/
│   ├── desktop-installer/
│   └── flash-tools/
├── sdk/
│   ├── native-app-sdk/
│   ├── ui-components/
│   └── tile-sdk/
├── assets/
│   ├── icons/
│   ├── themes/
│   ├── fonts/
│   └── motion-spec/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── ui/
│   └── performance/
└── tools/
    ├── scripts/
    ├── build/
    └── ci/
```

## 目录说明
### shell/
承载所有用户可见系统 UI。

### services/
主系统能力服务层，建议优先 Rust 化。

### engines/
承载动效、磁贴、主题、布局等核心引擎。

### bridge/
负责 Android 子系统与主系统之间的能力映射。

### runtime/
承载 Android Runtime 与兼容配置。

### platform/
负责设备、启动、恢复、内核与 OTA 相关能力。

### installer/
图形化刷机和安装器工具。

### sdk/
面向未来原生 App 与系统扩展能力。
