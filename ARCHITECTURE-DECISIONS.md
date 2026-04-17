# Architecture Decisions

本文档记录 TileFlow OS 当前阶段的重要架构决策与原因。

---

## ADR-001：采用“自定义主系统 + 安卓子系统兼容”路线
### 决策
系统不做 Android ROM 换皮，也不做完全脱离安卓生态的封闭系统，而是采用：
- 自定义 Host OS
- Android Compatibility Runtime
- Integration Layer 融合

### 原因
- Android ROM 换皮无法真正形成新系统体验
- 完全自研且兼容 Android 的成本极高
- 分层架构更适合逐步演进与验证

---

## ADR-002：首期以 Linux 为平台层基础
### 决策
平台层基于 Linux，而不是自研新内核。

### 原因
- 更容易兼容 Android 运行环境
- 有机会复用驱动和设备生态
- 降低硬件 bring-up 风险

---

## ADR-003：主系统服务优先使用 Rust
### 决策
Host OS Core 中的系统服务优先使用 Rust。

### 原因
- 系统服务需要性能与稳定性
- Rust 在内存安全方面更适合长期维护
- 适合服务、守护进程、策略层逻辑

---

## ADR-004：UI Shell 采用 QML + C++
### 决策
第一代 UI 壳层采用 Qt/QML + C++。

### 原因
- 更快做出漂亮、复杂、可动画化的系统 UI
- 便于磁贴、页面转场、控制中心等快速迭代
- 相比完全自研 UI 栈更现实

---

## ADR-005：Android 子系统尽量复用 Java/Kotlin + C/C++ 生态
### 决策
Android Runtime 层尊重现有 Android 技术栈，不强行统一为单一语言。

### 原因
- AOSP 既有能力大量建立在 Java/Kotlin + C/C++ 上
- 可最大限度复用现成组件和经验

---

## ADR-006：Alpha 阶段仅支持 1 台设备
### 决策
Alpha 阶段不追求多机型，优先打通单机型。

### 原因
- 多机型 bring-up 成本极高
- 单机型更适合验证交互、桥接与可运行闭环

---

## ADR-007：MVP 优先做体验闭环，而不是完整系统能力
### 决策
优先实现：
- Home Shell
- Tile Engine
- Motion Engine
- App Launch Bridge
- Notification Bridge
- Surface Embedding

### 原因
- 这些模块决定用户是否认为它是“新系统”
- 完整 OTA / 账号 / 原生 SDK 等可后置
