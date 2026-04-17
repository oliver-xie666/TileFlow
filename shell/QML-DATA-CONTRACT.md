# QML Data Contract

## Goal
Align QML placeholder pages with the Rust-side UI adapter model shape.

---

## 1. UiTileModel → QML contract
Rust-side source:
- `shell/home-shell/src/ui_adapter.rs`

Current Rust fields:
- `id: String`
- `title: String`
- `subtitle: String`
- `size: TileSize`
- `row: usize`
- `column: usize`
- `accent_color: String`

Current bridge payload fields:
- `id`
- `title`
- `subtitle`
- `size`
- `row`
- `column`
- `accentColor`
- `onClickEvent`
- `onClickTarget`

Rust event receiver API:
- `UiBridgeEvent::new(event_name, target)`
- `handle_bridge_event(&event)`

Temporary runtime adapter entrypoints:
- `dispatch_tile_click(&UiBridgeTilePayload)`
- `dispatch_qml_bridge_event(event_name, target)`

Current QML-facing placeholder fields:
- `id`
- `title`
- `subtitle`
- `size`
- `row`
- `column`
- `accentColor`
- `onClickEvent`
- `onClickTarget`

### Notes
- `accentColor` remains camelCase at the QML boundary
- `size` is currently stringified from the Rust enum in the bridge layer
- `onClickEvent` and `onClickTarget` define the semantic event contract for future callbacks

---

## 2. UiAppModel → QML contract
Rust-side source:
- `shell/app-grid/src/ui_adapter.rs`

Current Rust fields:
- `id: String`
- `package_name: String`
- `label: String`

Current bridge payload fields:
- `id`
- `packageName`
- `label`
- `onClickEvent`
- `onClickTarget`

Rust event receiver API:
- `UiBridgeEvent::new(event_name, target)`
- `handle_bridge_event(&event)`

Temporary runtime adapter entrypoints:
- `dispatch_app_click(&UiBridgeAppPayload)`
- `dispatch_qml_bridge_event(event_name, target)`

Current QML-facing placeholder fields:
- `id`
- `packageName`
- `label`
- `onClickEvent`
- `onClickTarget`

### Notes
- QML uses `packageName` in camelCase
- Rust uses `package_name` in snake_case
- the bridge layer normalizes naming during exposure
- app open semantics are represented by `launch-app` + package name target

---

## 3. Current bridge status
### Home tiles
- QML uses a `tileModels` array shaped like future UI tile models
- placeholder tile component consumes explicit fields instead of hardcoded per-tile blocks
- tile clicks emit a semantic `bridgeEvent(eventName, target)` signal
- Rust has a matching semantic event receiver API
- runtime adapter maps either payload clicks or direct string callbacks into that Rust API

### App grid
- QML uses an `appModels` array shaped like future UI app models
- repeated rows are driven by model data rather than isolated hardcoded rectangles
- row clicks and button clicks emit a semantic `bridgeEvent(eventName, target)` signal
- Rust has a matching semantic event receiver API
- runtime adapter maps either payload clicks or direct string callbacks into that Rust API

---

## 4. Event contract v0
### Tile events
- apps tile: `open-app-grid`, `app-grid`
- default placeholder tiles: `noop`, `<tile id>`

### App events
- app row/button: `launch-app`, `<packageName>`

These are semantic bridge events.
The Rust-side receiver and runtime adapter exist, but live Qt/QML callback plumbing is still pending.

---

## 5. Next step
When a concrete Rust↔QML bridge is chosen, replace:
- `tileModels` placeholder array
- `appModels` placeholder array
- console/debug-only QML bridge event handling

with live data and callback plumbing exposed from Rust adapters and routed through `dispatch_qml_bridge_event(...)` into the Rust event receiver API.
