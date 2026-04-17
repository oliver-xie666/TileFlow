# Runtime Bridge Plan

## Goal
Connect live QML callbacks to the existing Rust semantic event pipeline without locking TileFlow into a heavyweight Qt binding too early.

Current Rust-side chain already exists:
1. `ui_adapter.rs` builds UI-facing data
2. `ui_bridge.rs` exposes QML-facing payload fields
3. `runtime_bridge.rs` converts payload click metadata into Rust events
4. `ui_events.rs` decides semantic actions

What is still missing is the live callback entrypoint from QML runtime code.

---

## Phase 0 — Current state
Already implemented:
- QML placeholder models carry `onClickEvent` and `onClickTarget`
- QML emits semantic `bridgeEvent(eventName, target)` signals
- Rust defines `UiBridgeEvent`
- Rust defines `handle_bridge_event(...)`
- Rust runtime adapter dispatches payload click metadata into the event API
- tests cover payload contract and runtime adapter dispatch behavior

Current limitation:
- no live Qt/QML runtime callback is wired into Rust yet

---

## Phase 1 — Introduce a live callback entry API in Rust
### Goal
Create a tiny boundary function that any future Qt/QML integration layer can call.

### Proposed home-shell API
File:
- `shell/home-shell/src/runtime_bridge.rs`

Add functions like:
- `dispatch_tile_click(payload: &UiBridgeTilePayload)`
- `dispatch_qml_bridge_event(event_name: &str, target: &str)`

### Proposed app-grid API
File:
- `shell/app-grid/src/runtime_bridge.rs`

Add functions like:
- `dispatch_app_click(payload: &UiBridgeAppPayload)`
- `dispatch_qml_bridge_event(event_name: &str, target: &str)`

### Why
This makes the future runtime technology thin and replaceable:
- QML/Qt binding layer only forwards strings
- semantic routing stays in Rust
- no duplicate business logic in QML or adapter glue

---

## Phase 2 — Runtime integration options
### Option A: C++/Qt adapter forwards QML signal to Rust
Shape:
- QML emits `bridgeEvent(eventName, target)`
- C++ QObject receives signal
- C++ calls Rust FFI shim
- Rust FFI shim calls `dispatch_qml_bridge_event(...)`

Pros:
- natural Qt integration
- strong separation between runtime and Rust core

Cons:
- more glue code
- more moving parts for solo prototyping

### Option B: Dedicated Rust↔Qt binding library
Shape:
- QML signal binds more directly into Rust-exposed object/method
- Rust method forwards to `dispatch_qml_bridge_event(...)`

Pros:
- fewer layers
- potentially cleaner if the chosen bridge library is stable

Cons:
- stronger lock-in to chosen bridge framework
- setup cost before UI runtime stabilizes

### Option C: Temporary JSON/debug callback channel
Shape:
- QML logs or serializes callback payloads to a host layer
- host layer forwards them into Rust

Pros:
- fastest visible prototype path
- useful while runtime is still fluid

Cons:
- not a long-term architecture

---

## Recommended next implementation step
1. add `dispatch_qml_bridge_event(event_name, target)` to both runtime bridge modules
2. add tests for direct string-based callback dispatch
3. keep QML semantic event names unchanged
4. defer real Qt binding choice until toolchain/runtime setup begins

---

## Contract to preserve
### Event names
Home shell:
- `open-app-grid`
- `noop`

App grid:
- `launch-app`

### Targets
Home shell:
- `app-grid`
- tile ids for placeholders

App grid:
- package name strings

### Rust outcomes
Home shell:
- `navigate-app-grid`
- `unhandled-home-event`

App grid:
- `launch-app`
- `unhandled-app-event`

---

## Success criteria for next step
After the next implementation slice, TileFlow should have:
- payload-based dispatch API
- direct string-based live callback dispatch API
- tests proving both paths hit the same Rust semantic handler
- documentation for where a future Qt runtime should plug in
