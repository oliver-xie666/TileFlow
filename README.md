# TileFlow OS Documentation Hub

欢迎来到 TileFlow 项目文档中心。

本目录汇总了当前阶段关于 **“自定义主系统 + 安卓子系统兼容”** 的全部前期方案、架构、设计文档、技术清单、路线图和执行计划。

## 文档导航

### 01-overview
- `project-overview.md` — 项目概览、目标、定位、核心价值
- `solution-summary.md` — 方案总览与关键结论

### 02-architecture
- `system-architecture.md` — 系统分层架构与模块说明
- `module-architecture.md` — 模块级架构拆解
- `architecture-diagram-mermaid.md` — Mermaid 架构图（适合汇报/白板）
- `flow-diagrams-mermaid.md` — 启动、通知桥接、权限映射流程图

### 03-product
- `prd-technical-spec-v0.2.md` — PRD + 技术方案合并版
- `system-design-v0.1.md` — 正式系统设计文档 v0.1
- `product-positioning.md` — 产品定位与一句话定义

### 04-technology
- `technology-stack.md` — 技术栈清单
- `programming-languages.md` — 编程语言分层建议
- `team-roles.md` — 团队配置与岗位职责（可按单人项目裁剪）

### 05-roadmap
- `mvp-priority-roadmap.md` — MVP 优先级路线图
- `six-month-roadmap.md` — 6 个月开发计划（按月）
- `weekly-plan-24-weeks.md` — 24 周任务表（按周）
- `milestone-board-template.md` — 里程碑看板模板
- `issue-backlog.md` — Issue 清单

### 06-reference
- `feature-list.md` — 功能需求总表（P0/P1/P2）
- `risks-and-mitigations.md` — 风险清单与应对策略
- `design-principles.md` — 视觉、交互、动效、磁贴原则
- `project-structure.md` — 推荐项目目录结构
- `MOTION-SPEC.md` — 动效规范
- `TILE-SPEC.md` — 磁贴规范
- `DEVICE-SELECTION.md` — 首台设备选择指南

### 项目执行文件
- `TASKS.md` — 单人开发任务树
- `BOOTSTRAP-PLAN.md` — 从空仓库到第一个 demo 的落地顺序
- `ROADMAP-KANBAN-IMPORT.csv` — 可导入项目管理工具的任务表

## 推荐阅读顺序
1. `01-overview/project-overview.md`
2. `03-product/prd-technical-spec-v0.2.md`
3. `02-architecture/system-architecture.md`
4. `06-reference/project-structure.md`
5. `TASKS.md`
6. `BOOTSTRAP-PLAN.md`

## 当前目标
第一阶段目标不是做完整商用系统，而是做出一个可运行的 Alpha：
- 自定义首页与磁贴系统
- 统一动效系统
- Android App 启动与整合
- 通知、任务切换、控制中心等核心系统闭环
- 单机型演示版
