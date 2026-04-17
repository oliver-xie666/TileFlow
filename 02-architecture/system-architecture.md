# 系统分层架构

## 总体架构

```text
┌─────────────────────────────────────────────────────────────┐
│                      用户交互层 / UX Layer                  │
│  Lock Screen / Home Shell / Live Tiles / App Grid          │
│  Control Center / Notifications / Task Switcher            │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                 主系统框架层 / Host OS Framework            │
│  Window Manager / Motion Engine / Tile Engine / Theme      │
│  Notification / Settings / Files / Permissions / Search    │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                 融合层 / Integration Layer                  │
│  Notification Bridge / File Bridge / Permission Mapping    │
│  Surface Embedding / Input Bridge / Intent Bridge          │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│              安卓子系统 / Android Compatibility Runtime     │
│  ART / Package Manager / Activity Manager / Binder / APIs  │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                 系统底层 / Platform Layer                  │
│  Linux Kernel / Drivers / Security / Recovery / OTA        │
└─────────────────────────────────────────────────────────────┘
```

## 各层职责

### 1. 用户交互层 / UX Shell
负责全部用户可见界面与主要交互：
- 锁屏
- 首页磁贴
- App Grid
- 控制中心
- 通知中心
- 多任务
- 设置 UI

### 2. 主系统能力层 / Host OS Core
负责系统本体能力：
- 窗口/场景协调
- 动效系统
- 磁贴引擎
- 主题引擎
- 通知系统
- 权限中心
- 文件与分享
- 搜索与索引
- OTA

### 3. 融合层 / Integration Layer
负责把 Android 子系统转换为主系统体验：
- 应用启动桥接
- 通知映射
- 权限映射
- 文件选择/分享映射
- Surface 嵌入
- 输入法与输入事件桥接

### 4. 安卓子系统 / Android Runtime
负责运行 Android App：
- APK 安装
- ART runtime
- Activity/Service 生命周期
- Binder IPC
- Android API 支持

### 5. 平台层 / Linux Platform
负责硬件和底层平台：
- Linux 内核
- 输入、显示、音频、相机、传感器
- 容器、安全隔离
- 引导、Recovery、OTA
