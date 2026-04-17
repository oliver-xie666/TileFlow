# Rust ↔ QML data bridge plan

## Goal
Define the first bridge shape between Rust-side mock data and QML-side rendering.

## Constraints
At this stage, we do not want to lock into a final UI runtime integration strategy too early.
So the first bridge should be:
- simple
- mock-friendly
- replaceable later

## Recommended first-step architecture
### Rust side
Create lightweight adapter modules that convert internal Rust models into UI-facing data.

Examples:
- TileModel -> UiTileModel
- AppMetadata -> UiAppModel

### QML side
Keep the first UI layer ready to consume:
- a list model
- plain fields like title, subtitle, packageName, size, row, column

## First phase bridge approach
1. Rust loads internal models from engines/bridge crates
2. Rust adapters convert them to UI models
3. UI models are serialized or exposed through a future bridge layer
4. QML renders them without needing direct knowledge of internal engine structs

## Why use adapters first
- keeps QML independent of engine internals
- makes later runtime changes safer
- allows mock and real data to share the same UI contract

## Immediate next implementation target
Create placeholder Rust adapter files in:
- `shell/home-shell/src/ui_adapter.rs`
- `shell/app-grid/src/ui_adapter.rs`

These files should define UI-facing structs and mock conversion functions.
