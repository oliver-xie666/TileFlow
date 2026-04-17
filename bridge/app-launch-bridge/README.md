# app-launch-bridge

该模块负责从主系统启动 Android App。

## 职责
- 读取 app metadata
- 启动目标 app/activity
- 为 Home Shell 和 App Grid 提供统一启动入口

## 第一阶段目标
- 至少打通 app 列表读取
- 可从 App Grid 启动 Android App
- 可把 app 固定到首页生成 app tile
