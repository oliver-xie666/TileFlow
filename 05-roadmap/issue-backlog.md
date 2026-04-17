# Issue 清单（建议导入 GitHub Issues / Linear / Jira）

## Epic 1：Architecture & Foundation
1. 定义 TileFlow Alpha 范围与非目标
2. 完成系统架构文档 v0.1
3. 完成模块级架构图与 Mermaid 图
4. 冻结技术栈与核心语言选择
5. 建立仓库结构与基础工程模板

## Epic 2：Home Shell
6. 创建 Home Shell 基础框架
7. 实现首页网格容器
8. 实现磁贴固定/移除能力
9. 实现磁贴拖拽与重排
10. 实现 App Grid 基础版
11. 实现首页搜索入口占位

## Epic 3：Tile Engine
12. 实现 Tile Layout Engine
13. 支持小/中/大尺寸磁贴
14. 实现静态磁贴模板：天气
15. 实现静态磁贴模板：日历
16. 实现静态磁贴模板：音乐
17. 实现静态磁贴模板：通知摘要
18. 设计动态磁贴刷新策略

## Epic 4：Motion System
19. 定义统一动画规范
20. 实现磁贴点击动画
21. 实现 App 启动转场
22. 实现返回首页动画
23. 实现页面切换过渡
24. 建立动效性能基准

## Epic 5：Android App Integration
25. 读取 Android App 列表
26. 提取 app icon / label / metadata
27. 实现 App Launch Bridge 基础版
28. 支持从 App Grid 启动 Android App
29. 支持将 Android App 固定到首页

## Epic 6：Surface Embedding
30. 设计窗口接入方案
31. 实现基础 Surface Embedding
32. 处理窗口焦点切换
33. 处理尺寸变化与旋转
34. 统一 App 打开/退出转场

## Epic 7：Notifications
35. 抓取 Android 通知事件
36. 建立主系统通知内部模型
37. 实现 Notification Bridge 基础版
38. 实现通知中心 UI
39. 实现磁贴角标 / 摘要更新
40. 实现锁屏简化通知样式

## Epic 8：System Core Features
41. 实现 Control Center 基础版
42. 实现 Task Switcher 基础版
43. 实现 Permission Mapping：通知
44. 实现 Permission Mapping：存储
45. 实现 Permission Mapping：相机/麦克风
46. 实现 File Picker Bridge
47. 实现 Share Bridge
48. 实现剪贴板联动
49. 完成 Settings 最小版

## Epic 9：Performance & Packaging
50. 为动态磁贴实现节流策略
51. 做关键动画帧率 profiling
52. 回归测试核心流程
53. 适配首台目标设备
54. 打包 Alpha 演示镜像
55. 输出 Demo 脚本与已知问题清单
