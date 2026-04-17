# 编程语言建议

## 总体建议
如果目标是“能做出来且工程上可落地”，推荐使用如下语言组合：

- 主系统服务：Rust
- UI 壳层：QML + C++
- 安卓桥接层：Rust + C++ + Java/Kotlin
- Android 子系统：Java/Kotlin + C/C++
- 平台层：C + Rust
- 安装器：Rust + Tauri

## 各模块语言分配
| 模块 | 推荐语言 |
|---|---|
| Home Shell / 桌面 | QML + C++ |
| Lock Screen / 控制中心 | QML + C++ |
| 动画引擎核心 | Rust / C++ |
| Tile Engine 核心 | Rust |
| 主题系统 | Rust + QML |
| 通知系统 | Rust |
| 权限中心 | Rust |
| 文件 / 分享服务 | Rust |
| 窗口管理器 / 合成器 | Rust / C++ |
| Android Bridge | Rust + C++ + Java/Kotlin |
| Android Runtime | Java/Kotlin + C/C++ |
| Kernel / Driver | C / Rust |
| OTA / 升级服务 | Rust |
| 刷机工具 | Rust + Tauri |

## 选择理由
### 为什么主系统服务选 Rust
- 性能好
- 内存安全
- 适合写系统服务、守护进程和策略层

### 为什么 UI 壳层选 QML + C++
- 更容易快速做出漂亮、流畅、可配置的系统 UI
- 动效和组件开发效率高

### 为什么 Android 子系统继续保留 Java/Kotlin + C/C++
- Android 生态本身如此
- 可以最大化复用已有 AOSP 组件和经验
