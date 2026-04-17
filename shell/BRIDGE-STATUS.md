# Bridge Status

## Goal
Track how far TileFlow has progressed in aligning:
1. internal models
2. UI adapter models
3. bridge payloads
4. QML contracts
5. QML → Rust event semantics
6. Rust-side callback API shape
7. temporary runtime adapter layer
8. live string-based callback entrypoints

---

## Home Shell / Tile path
### Internal model
Source:
- `engines/tile-engine/src/models.rs`

Fields:
- `id`
- `title`
- `size`

### Layout model
Source:
- `engines/tile-engine/src/layout.rs`

Fields:
- `id`
- `row`
- `column`

### UI adapter model
Source:
- `shell/home-shell/src/ui_adapter.rs`

Fields:
- `id`
- `title`
- `subtitle`
- `size`
- `row`
- `column`
- `accent_color`

### Bridge payload
Source:
- `shell/home-shell/src/ui_bridge.rs`

Fields:
- `id`
- `title`
- `subtitle`
- `size`
- `row`
- `column`
- `accentColor`
- `onClickEvent`
- `onClickTarget`

### Rust event API
Source:
- `shell/home-shell/src/ui_events.rs`

Types:
- `UiBridgeEvent`
- `UiBridgeEventOutcome`

Current handler mapping:
- `open-app-grid / app-grid` → `accepted / navigate-app-grid`
- everything else → `ignored / unhandled-home-event`

### Temporary runtime adapter
Source:
- `shell/home-shell/src/runtime_bridge.rs`

Current entrypoints:
- `dispatch_tile_click(&UiBridgeTilePayload)`
- `dispatch_qml_bridge_event(event_name, target)`

### QML contract
Source:
- `shell/QML-DATA-CONTRACT.md`
- `shell/home-shell/ui/HomeTilesPage.qml`

QML fields:
- `id`
- `title`
- `subtitle`
- `size`
- `row`
- `column`
- `accentColor`
- `onClickEvent`
- `onClickTarget`

### Event skeleton
- `HomeTilesPage.qml` emits `bridgeEvent(eventName, target)`
- `PlaceholderTile.qml` maps clicks into semantic bridge events
- `apps` tile emits `open-app-grid / app-grid`
- `runtime_bridge.rs` accepts either payload-based dispatch or direct string-based live callbacks
- `main.rs` demonstrates dispatch through the runtime adapter

### Remaining gap
- `size` currently stringified from Rust enum
- no real Qt/QML callback receiver wired yet
- runtime adapter is ready, but no live UI binding invokes it yet

---

## App Grid / App Launch path
### Internal model
Source:
- `bridge/app-launch-bridge/src/metadata.rs`

Fields:
- `id`
- `package_name`
- `label`

### UI adapter model
Source:
- `shell/app-grid/src/ui_adapter.rs`

Fields:
- `id`
- `package_name`
- `label`

### Bridge payload
Source:
- `shell/app-grid/src/ui_bridge.rs`

Fields:
- `id`
- `packageName`
- `label`
- `onClickEvent`
- `onClickTarget`

### Rust event API
Source:
- `shell/app-grid/src/ui_events.rs`

Types:
- `UiBridgeEvent`
- `UiBridgeEventOutcome`

Current handler mapping:
- `launch-app / <package>` → `accepted / launch-app`
- everything else → `ignored / unhandled-app-event`

### Temporary runtime adapter
Source:
- `shell/app-grid/src/runtime_bridge.rs`

Current entrypoints:
- `dispatch_app_click(&UiBridgeAppPayload)`
- `dispatch_qml_bridge_event(event_name, target)`

### QML contract
Source:
- `shell/QML-DATA-CONTRACT.md`
- `shell/app-grid/ui/AppGrid.qml`

QML fields:
- `id`
- `packageName`
- `label`
- `onClickEvent`
- `onClickTarget`

### Event skeleton
- `AppGrid.qml` emits `bridgeEvent(eventName, target)`
- row clicks and Open button clicks both emit semantic launch events
- each app row carries `launch-app / <packageName>`
- `runtime_bridge.rs` accepts either payload-based dispatch or direct string-based live callbacks
- `main.rs` demonstrates dispatch through the runtime adapter

### Remaining gap
- no real Qt/QML callback receiver wired yet
- runtime adapter is ready, but no live UI binding invokes it yet

---

## Tests added
- `shell/home-shell/tests/qml_bridge_contract.rs`
- `shell/app-grid/tests/qml_bridge_contract.rs`

Coverage focus:
- bridge payload contract
- event field contract
- Rust event handler accept/ignore behavior
- runtime adapter payload dispatch behavior
- runtime adapter direct string dispatch behavior

---

## Repo bootstrap status
- git repo initialized
- default branch renamed to `main`
- root `.gitignore` added
- first commit not created yet
- remote not configured yet

---

## Current assessment
### Good
- model layering is clear
- bridge payload naming matches QML style
- UI contracts align with bridge payloads
- QML → Rust event names are defined at the contract layer
- Rust side has a stable semantic event API surface
- temporary runtime adapter layer exists
- live string-based callback entrypoints now exist
- project is now ready to be uploaded into a git hosting repo

### Still missing
- chosen runtime bridge implementation
- actual callback plumbing from QML runtime into Rust functions
- enum/string handling strategy for long-term UI exposure
- runtime smoke tests once Rust toolchain is available
- initial git commit + remote push

## Recommended next step
1. create the first commit and upload/push the repository
2. choose the first Qt/QML ↔ Rust bridge technology
3. connect live QML callbacks into `dispatch_qml_bridge_event(...)`
