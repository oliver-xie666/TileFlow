# PRD + 技术方案合并版 v0.2

## 0. 一句话定义
TileFlow OS 是一个自定义主系统 + 安卓子系统兼容的移动操作系统：主系统提供全新的磁贴式桌面、统一动效与系统交互；安卓子系统提供 Android App 生态兼容；两者通过融合层进行通知、权限、窗口、文件、分享等能力映射。

## 1. 背景与机会
### 背景
- Android 开放但体验分裂、视觉统一性弱
- iOS 动效和交互一致性强，但系统开放性差
- Windows Phone 的磁贴设计在信息直达上仍有独特价值

### 机会
- 继承 Android App 生态
- 用自定义主系统重建体验一致性
- 用磁贴提供更强的信息直达能力
- 靠交互层创新形成差异化

## 2. 产品目标
### Alpha 阶段目标（6个月）
1. 新主系统交互成立
2. Android App 能被自然整合
3. 磁贴 + 动效具备明显吸引力

### 非目标
- 不支持多机型
- 不追求 Android API 100%兼容
- 不做完整第一方 App 生态
- 不自研全新内核

## 3. 目标用户
- ROM / 刷机用户
- 系统爱好者
- Android 开发者
- 喜欢新交互和高信息密度界面的极客用户

## 4. 核心价值主张
1. 不是安卓原生样子
2. 还能跑安卓 App
3. 首页本身就是信息面板
4. 系统级统一动效

## 5. 核心使用场景
### A：首页即看信息
天气、日历、待办、音乐、通知摘要直接可见。

### B：从磁贴流畅打开安卓 App
点击磁贴后使用统一动画打开 Android App。

### C：通知统一管理
Android 通知被映射到主系统通知中心与角标系统。

### D：任务切换顺滑
通过手势和任务卡片在不同 Android App 间切换。

## 6. 功能需求
### P0（Alpha 必须）
- Home Shell
- Tile Engine（静态版 → 基础动态版）
- Motion Engine（基础版）
- Android App Launch Bridge
- Surface Embedding（基础版）
- Notification Bridge（基础版）
- Settings（最小版）

### P1（Alpha 增强）
- Control Center
- Task Switcher
- Permission Mapping
- File & Share Bridge
- Tile Engine 动态版

### P2（后续）
- OTA
- GUI 刷机工具
- Native App SDK
- 第一方应用
- 账号与同步

## 7. 系统架构方案
### 分层结构
1. UX Shell
2. Host OS Core
3. Integration Layer
4. Android Compatibility Runtime
5. Platform Layer

### 模块划分
详见 architecture 目录文档。

## 8. 技术选型
- 主系统服务：Rust
- UI Shell：QML + C++
- 动画/窗口/合成器：Rust / C++
- Tile Engine：Rust + QML
- 融合层：Rust + C++ + Java/Kotlin
- Android 子系统：Java/Kotlin + C/C++
- 平台层：C + Rust
- 安装器：Rust + Tauri

## 9. 非功能需求
### 性能
- 首页交互流畅
- 关键动画目标 60fps 起步
- 动态磁贴刷新具备节流策略

### 稳定性
- 主系统故障不能导致 Android 子系统不可恢复

### 安全
- Android App 运行在隔离兼容环境中
- 权限映射清晰

### 可维护性
- 模块分层清晰
- Host OS 与 Android Runtime 解耦

## 10. 风险与对策
- 割裂感 → 优先投入 Surface Embedding + Motion
- 通知不统一 → 尽早实现 Notification Bridge
- 权限双弹窗 → 做 Permission Mapping
- 性能下降 → 节流策略 + 性能基准
- 范围失控 → 严格 P0/P1/P2 分层

## 11. Alpha 里程碑
- M1：架构冻结 + 原型确认
- M2：首页壳层跑通
- M3：可打开 Android App
- M4：安卓 App 初步不割裂
- M5：系统核心闭环基本成型
- M6：Alpha 可演示版本
