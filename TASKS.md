# TASKS

本文件把 issue backlog 收敛为适合单人开发的任务树，强调：
- 优先级
- 依赖关系
- 阶段目标
- 单人项目节奏

---

## Phase 0：项目基础与收敛
### 目标
把仓库从“文档集合”变成“可开工的工程仓库”。

### P0
- [ ] 冻结 Alpha 范围与非目标
  - 依赖：无
  - 输出：Alpha 范围说明
- [ ] 确认首台目标设备
  - 依赖：DEVICE-SELECTION.md
  - 输出：目标设备结论
- [ ] 建立真实目录结构与模块边界
  - 依赖：project-structure.md
  - 输出：shell/services/engines/bridge/runtime/platform 目录
- [ ] 为核心目录补充 README 占位文件
  - 依赖：目录结构创建完成
  - 输出：每个核心模块的职责说明

### P1
- [ ] 建立最小构建约定
  - 依赖：目录结构
  - 输出：构建策略说明（先文档、后工程）

---

## Phase 1：Shell 骨架
### 目标
先做出“看起来像系统”的可见外壳。

### P0
- [ ] 创建 Home Shell 基础框架
  - 依赖：Phase 0
  - 输出：首页主容器
- [ ] 创建 App Grid 基础框架
  - 依赖：Home Shell
  - 输出：应用列表容器
- [ ] 创建首页网格布局容器
  - 依赖：Home Shell
  - 输出：Tile Grid 占位布局

### P1
- [ ] 创建首页搜索入口占位
- [ ] 创建 Lock Screen 占位
- [ ] 创建 Settings UI 占位

---

## Phase 2：Tile Engine 静态能力
### 目标
让首页真正具备磁贴系统。

### P0
- [ ] 实现 Tile Layout Engine 基础版
  - 依赖：首页网格容器
  - 输出：支持网格排布
- [ ] 支持 S/M/L 三种磁贴尺寸
  - 依赖：Layout Engine
  - 输出：基础尺寸渲染
- [ ] 实现固定/移除逻辑
  - 依赖：App Grid + Layout Engine
  - 输出：可从 app 到 tile
- [ ] 实现拖拽与重排
  - 依赖：固定逻辑
  - 输出：首页重排能力

### P1
- [ ] 天气磁贴模板
- [ ] 日历磁贴模板
- [ ] 音乐磁贴模板
- [ ] 通知摘要磁贴模板

---

## Phase 3：Motion 基础
### 目标
建立统一动效语言。

### P0
- [ ] 落地 Motion Spec v0.1
  - 依赖：MOTION-SPEC.md
  - 输出：时长/曲线配置
- [ ] 实现磁贴点击动画
  - 依赖：Tile Engine
  - 输出：点击反馈
- [ ] 实现页面切换动画
  - 依赖：Shell 骨架
  - 输出：基础系统过渡

### P1
- [ ] 建立性能基线
- [ ] 记录关键路径帧率数据

---

## Phase 4：Android App 启动闭环
### 目标
完成“主系统可以启动 Android App”。

### P0
- [ ] 读取 Android App 列表
  - 依赖：runtime 方案确定
  - 输出：app metadata 数据源
- [ ] 提取 icon / label / package metadata
  - 依赖：app 列表
  - 输出：可展示应用信息
- [ ] 实现 App Launch Bridge 基础版
  - 依赖：metadata + bridge 目录
  - 输出：主系统启动 app
- [ ] 支持从 App Grid 启动 Android App
  - 依赖：App Grid + Launch Bridge
  - 输出：应用列表可用
- [ ] 支持将 Android App 固定到首页
  - 依赖：Launch Bridge + Tile Engine
  - 输出：app tile

---

## Phase 5：融合体验第一步
### 目标
让 Android App 不像外来窗口。

### P0
- [ ] 设计 Surface Embedding 路径
  - 依赖：Launch Bridge
  - 输出：窗口接入方案
- [ ] 实现基础 Surface Embedding
  - 依赖：窗口接入方案
  - 输出：至少 3 个 app 可托管
- [ ] 抓取 Android 通知事件
  - 依赖：runtime + bridge
  - 输出：通知输入链路
- [ ] 建立主系统通知内部模型
  - 依赖：通知输入链路
  - 输出：统一通知数据结构
- [ ] 实现 Notification Bridge 基础版
  - 依赖：通知模型
  - 输出：通知中心可见
- [ ] 实现通知中心 UI
  - 依赖：Notification Bridge
  - 输出：通知列表

### P1
- [ ] 锁屏通知简化样式
- [ ] 磁贴角标与摘要更新

---

## Phase 6：核心系统闭环
### 目标
让系统从“概念可演示”变成“基础可用”。

### P0
- [ ] 实现 Settings 最小版
  - 依赖：Shell 骨架
  - 输出：主题/网络/应用管理/权限/关于
- [ ] 适配首台目标设备
  - 依赖：Platform 目录和设备路线
  - 输出：Alpha 可运行
- [ ] 打包 Alpha 演示镜像
  - 依赖：首台设备适配
  - 输出：镜像包
- [ ] 输出 Demo 脚本与已知问题清单
  - 依赖：演示镜像
  - 输出：演示资料

### P1
- [ ] Task Switcher 基础版
- [ ] Control Center 基础版
- [ ] Permission Mapping：通知/存储/相机/麦克风
- [ ] File Picker Bridge
- [ ] Share Bridge
- [ ] 动态磁贴刷新策略与 4 个动态模板

---

## 单人开发优先顺序（建议）
1. Phase 0
2. Phase 1
3. Phase 2
4. Phase 4
5. Phase 3
6. Phase 5
7. Phase 6

## 为什么不是先做所有漂亮动效
因为单人开发更需要先证明：
- 首页可用
- app 可启动
- bridge 有路径
- 然后再统一打磨 Motion
