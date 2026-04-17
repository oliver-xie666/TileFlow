# 模块级架构图

```text
┌──────────────────────────────────────────────────────────────────────┐
│                         1. 用户体验层 / UX Shell                     │
│  Lock Screen / Home Shell / Live Tiles / App Grid                   │
│  Global Search / Control Center / Notification Center               │
│  Task Switcher / Settings UI                                        │
└──────────────────────────────────────────────────────────────────────┘
                                 │
                                 ▼
┌──────────────────────────────────────────────────────────────────────┐
│                     2. 主系统能力层 / Host OS Core                   │
│  2.1 Shell Services                                                  │
│   - Session Manager                                                  │
│   - App Launcher Service                                             │
│   - Window/Scene Coordinator                                         │
│   - Gesture Router                                                   │
│                                                                      │
│  2.2 Experience Engines                                              │
│   - Motion Engine                                                    │
│   - Tile Engine                                                      │
│   - Theme Engine                                                     │
│   - Layout Engine                                                    │
│                                                                      │
│  2.3 System Services                                                 │
│   - Notification Service                                             │
│   - Permission Center                                                │
│   - File Service                                                     │
│   - Share Service                                                    │
│   - Clipboard Service                                                │
│   - Search Index Service                                             │
│   - Settings Service                                                 │
│   - Account/Profile Service                                          │
│   - Sync Service                                                     │
│   - Update/OTA Service                                               │
│                                                                      │
│  2.4 Native App Framework                                            │
│   - Native App SDK                                                   │
│   - UI Component Kit                                                 │
│   - Tile SDK                                                         │
│   - System Intents / Actions API                                     │
└──────────────────────────────────────────────────────────────────────┘
                                 │
                                 ▼
┌──────────────────────────────────────────────────────────────────────┐
│                     3. 融合层 / Integration Layer                    │
│  3.1 Android App Integration                                         │
│   - APK Registration Bridge                                          │
│   - App Icon/Metadata Bridge                                         │
│   - Intent/Deep Link Bridge                                          │
│   - Activity Launch Bridge                                           │
│                                                                      │
│  3.2 UX Translation Bridges                                          │
│   - Notification Bridge                                              │
│   - Permission Mapping Bridge                                        │
│   - File Picker Bridge                                               │
│   - Share Sheet Bridge                                               │
│   - Clipboard Bridge                                                 │
│   - Contacts/Calendar Bridge                                         │
│   - Media Session Bridge                                             │
│                                                                      │
│  3.3 Runtime/Window Bridges                                          │
│   - Surface Embedding Bridge                                         │
│   - Input Event Bridge                                               │
│   - IME Bridge                                                       │
│   - Audio Focus Bridge                                               │
│   - Sensor Bridge                                                    │
│   - Background Task Policy Bridge                                    │
│                                                                      │
│  3.4 Compatibility Policy Layer                                      │
│   - App Sandbox Rules                                                │
│   - Resource Limits                                                  │
│   - Battery Policy                                                   │
│   - Compatibility Fallback Rules                                     │
└──────────────────────────────────────────────────────────────────────┘
                                 │
                                 ▼
┌──────────────────────────────────────────────────────────────────────┐
│             4. 安卓子系统 / Android Compatibility Runtime            │
│  4.1 App Runtime                                                     │
│   - ART / Android Runtime                                            │
│   - Activity Manager                                                 │
│   - Service Manager                                                  │
│   - Package Manager                                                  │
│   - Content Providers                                                │
│                                                                      │
│  4.2 Android Framework APIs                                          │
│   - Notifications / Intents / Permissions                            │
│   - Storage / Media / Location / Sensors                             │
│                                                                      │
│  4.3 Native Android Infrastructure                                   │
│   - Binder / JNI / Native Libraries                                  │
│   - Graphics/Surface Interfaces                                      │
│                                                                      │
│  4.4 Compatibility Packaging                                         │
│   - APK Installer / Signature Verification                           │
│   - App Data Container / Runtime Profiles                            │
└──────────────────────────────────────────────────────────────────────┘
                                 │
                                 ▼
┌──────────────────────────────────────────────────────────────────────┐
│                   5. 平台层 / System Platform                        │
│  Linux Kernel / Memory / Networking / Filesystems                    │
│  Display / GPU / Touch / Audio / Camera / Sensors                    │
│  Security & Isolation / Containers / Boot / Recovery / OTA           │
└──────────────────────────────────────────────────────────────────────┘
```
