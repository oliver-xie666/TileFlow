# 系统设计文档 v0.1

## 项目代号
TileFlow OS

## 文档版本
v0.1

## 目标
构建一个非安卓原生交互的移动操作系统，具备：
- Android App 兼容运行能力
- iOS 级平滑动效
- Windows Phone 风格信息型磁贴首页
- 后续支持单机型刷入、OTA 与图形化安装器

## 1. 项目定位
TileFlow OS 是一个基于 Linux 平台构建的移动操作系统，采用自定义主系统（Host OS）承载所有核心交互体验，同时以内置安卓兼容子系统（Android Runtime Subsystem）提供 Android App 生态支持。

## 2. 设计目标
1. 不是安卓原生形态
2. 兼容安卓生态
3. 体验差异化
4. 可工程化落地

## 3. 总体架构
系统分为五层：
1. 用户体验层 / UX Shell
2. 主系统能力层 / Host OS Core
3. 融合层 / Integration Layer
4. 安卓子系统 / Android Compatibility Runtime
5. 平台层 / System Platform

## 4. 模块级架构
### 4.1 UX Shell
- Lock Screen
- Home Shell
- Live Tiles
- App Grid
- Global Search
- Control Center
- Notification Center
- Task Switcher
- Settings UI

### 4.2 Host OS Core
- Session Manager
- Window/Scene Coordinator
- Gesture Router
- Motion Engine
- Tile Engine
- Theme Engine
- Notification Service
- Permission Center
- File Service
- Share Service
- Clipboard Service
- Search Index Service
- Settings Service
- Update/OTA Service

### 4.3 Integration Layer
- App Launch Bridge
- Notification Bridge
- Permission Mapping
- File Picker Bridge
- Share Bridge
- Surface Embedding
- Input/IME Bridge
- Audio Focus Bridge
- Sensor Bridge

### 4.4 Android Runtime
- ART Runtime
- Activity Manager
- Package Manager
- Android APIs
- Binder/JNI
- APK Installer
- App Data Container

### 4.5 Platform
- Linux Kernel
- Display/GPU
- Touch/Input
- Audio
- Camera
- Sensors
- Security Isolation
- Boot/Recovery/OTA

## 5. 推荐技术栈
- 主系统服务：Rust
- UI Shell：QML + C++
- 动画/窗口管理：Rust / C++
- Tile Engine：Rust + QML
- 融合层：Rust + C++ + Java/Kotlin
- Android 子系统：Java/Kotlin + C/C++
- 平台层：Linux + C + Rust
- 安装器：Rust + Tauri

## 6. MVP 范围定义
### P0
- Home Shell
- App Grid
- Tile Engine（静态版）
- Motion Engine（基础版）
- Android App Launch Bridge
- Surface Embedding（基础版）
- Notification Bridge（基础版）
- Settings（最小版）

### P1
- Control Center
- Task Switcher
- Permission Mapping
- File/Share Bridge
- Tile Engine（动态版）

### P2
- OTA
- Installer / Flash Tool
- Native App SDK
- Account / Sync

## 7. 风险与难点
1. Surface Embedding
2. Notification / Permission / File Mapping
3. 性能与流畅度
4. 输入与窗口焦点
5. 设备适配

## 8. 阶段目标
- 阶段 1：体验原型
- 阶段 2：可运行系统
- 阶段 3：可刷入单机型
- 阶段 4：产品化
