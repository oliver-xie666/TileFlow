# 6 个月开发计划（按月）

## 第 1 月：系统原型与架构定型
- 明确产品定义与交互原则
- 确定技术栈
- 输出系统架构设计 v0.1
- 画 UX 原型图
- 定义 Motion 规范
- 搭建代码仓库、CI、基础工程模板

## 第 2 月：Home Shell + App Grid + Tile Engine 静态版
- 实现 Home Shell 基础框架
- 实现 App Grid
- 实现 Tile Layout Engine
- 支持固定应用、拖拽、缩放、基础分组
- 实现静态磁贴模板

## 第 3 月：Motion Engine + Android App Launch Bridge
- 实现 Motion Engine 基础版
- 统一动画时长与曲线
- 读取 Android App 元数据
- 支持启动 app/activity
- 支持把 Android App 固定为磁贴

## 第 4 月：Surface Embedding + Notification Bridge
- 设计并实现基础窗口托管
- 处理焦点、尺寸、前后台切换
- 实现 Notification Bridge
- 支持角标、摘要和统一通知样式

## 第 5 月：Control Center + Task Switcher + Permission/File 基础映射
- 实现 Control Center
- 实现 Task Switcher
- 覆盖通知/存储/相机/麦克风等权限映射
- 实现 File Picker / Share Bridge 基础版

## 第 6 月：动态磁贴 + 设置闭环 + 单机型演示版封装
- Tile Engine 动态版
- 完成 Settings 最小闭环
- 性能优化
- 适配 1 台目标设备
- 打包 Alpha 安装包 / 演示镜像
