# Contributing Guide

欢迎参与 TileFlow OS。

## 目标
本仓库当前处于架构与 Alpha 规划阶段，贡献目标优先围绕：
- 文档完善
- 架构收敛
- 模块拆分
- 原型与基础工程搭建

## 分支策略
建议使用：
- `main`：稳定文档和阶段性可运行代码
- `dev`：集成分支
- `feature/<name>`：功能开发分支
- `fix/<name>`：修复分支
- `docs/<name>`：文档分支

## Commit 规范
建议使用 Conventional Commits：
- `feat:` 新功能
- `fix:` 修复
- `docs:` 文档
- `refactor:` 重构
- `test:` 测试
- `build:` 构建
- `chore:` 杂项

示例：
- `feat: add home shell grid container`
- `docs: refine integration layer architecture`
- `fix: correct tile resize interaction`

## Pull Request 要求
每个 PR 应包含：
1. 变更说明
2. 涉及模块
3. 风险点
4. 验证方式
5. 截图/录屏（若涉及 UI）

## 代码评审重点
- 是否符合当前分层架构
- 是否破坏 Host OS 与 Android Runtime 解耦
- 是否遵循性能预算
- 是否影响统一动效与系统交互一致性
- 是否增加了不必要的复杂度

## 文档要求
任何新增模块建议同时补充：
- 模块职责
- 输入/输出接口
- 依赖关系
- 风险与已知限制

## 初期开发原则
- 先证明体验，不先追求完美架构
- 先单机型，不做多机型
- 先核心路径，不做大而全
- 所有范围变更都需要更新路线图与 issue 清单
