# 技术栈清单

## 核心语言
- Rust
- C++
- QML
- Java/Kotlin
- C

## 核心框架与能力
- Linux
- Qt / QML
- AOSP runtime 相关组件
- Binder / JNI
- OpenGL / Vulkan / Skia（按路线选择）
- 容器 / namespace / cgroups
- adb / fastboot / OTA 工具链

## 分层技术建议
### 主系统服务
- Rust

### UI Shell
- QML + C++

### 动画/窗口管理
- Rust / C++

### Tile Engine
- Rust + QML

### 融合层
- Rust + C++ + Java/Kotlin

### Android 子系统
- Java/Kotlin + C/C++

### 平台层
- Linux + C + Rust

### 安装器 / 刷机工具
- Rust + Tauri

## 必需工具链
- Git
- Cargo
- CMake / Meson
- Gradle
- clang / gcc
- adb / fastboot
- gdb / lldb
- perf / strace
- CI/CD
