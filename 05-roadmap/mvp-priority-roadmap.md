# MVP 优先级路线图

## MVP 目标
第一版不追求完整系统闭环，只证明：
1. 自定义主系统交互成立
2. Android App 能被接入而非生硬嵌入
3. 磁贴 + 动效是核心卖点

## P0：必须最先做
1. Home Shell
2. Motion Engine（基础版）
3. Android App Launch Bridge
4. Notification Bridge（基础版）
5. Surface Embedding / Window Hosting（基础版）
6. Settings（最小版）

## P1：第二阶段做
7. Control Center
8. Task Switcher
9. Tile Engine（动态版）
10. Permission Mapping
11. File / Share Bridge

## P2：第三阶段做
12. Account / Sync
13. OTA Update
14. Installer / Flash Tool
15. Native App SDK（极简版）

## 推荐开发顺序
### 阶段 1：证明视觉和交互
- Home Shell
- Tile Engine（静态）
- Motion Engine（基础）
- App Grid
- Android App 启动桥

### 阶段 2：证明融合体验
- Notification Bridge
- Surface Embedding
- Task Switcher
- Control Center
- Permission Mapping 基础版

### 阶段 3：证明可用性
- 动态磁贴
- File/Share Bridge
- Settings 完整化
- OTA 基础版
- 刷机工具基础版
