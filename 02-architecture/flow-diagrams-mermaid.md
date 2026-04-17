# Mermaid 流程图补充

本文档补充 3 张核心流程图：
1. 启动流程
2. 通知桥接流程
3. 权限映射流程

---

## 1. 启动流程

```mermaid
flowchart TD
    A[Bootloader / Recovery] --> B[Linux Kernel 启动]
    B --> C[Platform Services 初始化]
    C --> D[Host OS Core 启动]
    D --> E[Session Manager 初始化]
    E --> F[Window/Scene Coordinator 启动]
    F --> G[Home Shell 启动]
    G --> H[Tile Engine / Theme Engine / Motion Engine 加载]
    H --> I[Integration Layer 初始化]
    I --> J[Android Runtime 子系统启动]
    J --> K[读取已安装 Android Apps 元数据]
    K --> L[构建 Home Shell 首页磁贴与 App Grid]
    L --> M[系统进入可交互状态]
```

---

## 2. 通知桥接流程

```mermaid
flowchart TD
    A[Android App 产生通知] --> B[Android Runtime Notification APIs]
    B --> C[Notification Bridge 捕获事件]
    C --> D[通知模型标准化]
    D --> E[主系统 Notification Service]
    E --> F{通知类型}
    F -->|高优先级| G[通知中心 + 锁屏显示]
    F -->|普通通知| H[通知中心列表]
    F -->|摘要类| I[磁贴角标 / 摘要更新]
    G --> J[统一主系统样式渲染]
    H --> J
    I --> J
    J --> K[用户点击通知]
    K --> L[Intent / Deep Link Bridge]
    L --> M[启动目标 Android App 或主系统页面]
```

---

## 3. 权限映射流程

```mermaid
flowchart TD
    A[Android App 请求权限] --> B[Android Runtime 权限接口]
    B --> C[Permission Mapping Bridge]
    C --> D{是否已存在主系统授权记录}
    D -->|是| E[返回已映射权限结果]
    D -->|否| F[转发到主系统 Permission Center]
    F --> G[主系统统一权限弹窗]
    G --> H{用户选择}
    H -->|允许| I[写入主系统权限记录]
    H -->|拒绝| J[写入拒绝记录]
    I --> K[回传映射结果给 Android Runtime]
    J --> K
    K --> L[Android App 收到权限结果]
```
