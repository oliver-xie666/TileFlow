# 里程碑看板模板

## 使用方式
建议将本模板导入 Notion / 飞书多维表 / GitHub Projects / Jira。

---

## 看板分组
- Backlog
- This Month
- This Week
- In Progress
- Review
- Blocked
- Done

---

## 字段模板
| 字段 | 说明 |
|---|---|
| Title | 任务标题 |
| Milestone | M1 / M2 / M3 / M4 / M5 / M6 |
| Priority | P0 / P1 / P2 |
| Owner | 负责人 |
| Module | Shell / Motion / Bridge / Runtime / Platform |
| Status | Backlog / In Progress / Review / Done |
| Risk | Low / Medium / High |
| Depends On | 依赖项 |
| Deliverable | 交付物 |
| Acceptance Criteria | 验收标准 |

---

## 里程碑定义
### M1：架构冻结 + 原型确认
- 文档完成
- UX 原型完成
- 技术栈定版
- 工程骨架跑通

### M2：首页壳层跑通
- Home Shell 可交互
- App Grid 可展示
- Tile Engine 静态版可用

### M3：可打开 Android App
- Motion Engine 基础可用
- Android App Launch Bridge 打通

### M4：安卓 App 初步不割裂
- Surface Embedding 初版
- Notification Bridge 初版

### M5：系统核心闭环形成
- Task Switcher
- Control Center
- Permission / File 基础映射

### M6：Alpha 演示版
- 动态磁贴
- Settings 最小闭环
- 单机型封装
- Demo 物料

---

## 示例卡片
### 卡片 1
- Title: 实现 App Launch Bridge 基础版
- Milestone: M3
- Priority: P0
- Module: Bridge
- Deliverable: 支持读取 app 列表并启动目标 Android App
- Acceptance Criteria: 可从 App Grid 正常启动至少 3 个 Android App

### 卡片 2
- Title: 完成 Home Shell 拖拽重排
- Milestone: M2
- Priority: P0
- Module: Shell
- Deliverable: 支持磁贴拖拽和重排
- Acceptance Criteria: 用户可自由调整磁贴顺序且状态持久化
