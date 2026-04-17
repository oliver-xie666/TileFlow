# Naming Conventions

## Goal
Define naming rules across TileFlow layers so that data flows remain predictable.

---

## 1. Internal Rust models
Applies to:
- engine models
- bridge/internal models
- service/domain structs

### Rule
Use **snake_case**.

### Examples
- `package_name`
- `accent_color`
- `tile_size`

### Why
- idiomatic Rust
- consistent with Rust tooling and conventions

---

## 2. Rust UI adapter models
Applies to:
- `UiTileModel`
- `UiAppModel`

### Rule
Keep **snake_case** on the Rust side.

### Examples
- `accent_color`
- `package_name`

### Why
- adapters are still Rust-native types
- easier to keep them aligned with internal data structures

---

## 3. Bridge payloads (QML-facing)
Applies to:
- `UiBridgeTilePayload`
- `UiBridgeAppPayload`

### Rule
Use **camelCase** for fields that are intended to align with QML properties.

### Examples
- `accentColor`
- `packageName`

### Why
- QML property naming is typically camelCase
- reduces mental translation at the UI layer
- keeps the bridge boundary explicit

---

## 4. QML models and properties
Applies to:
- `tileModels`
- `appModels`
- component properties

### Rule
Use **camelCase**.

### Examples
- `packageName`
- `accentColor`
- `rowIndex`
- `columnIndex`

---

## 5. Conversion boundary
### Rule
Naming conversion should happen at the **bridge payload layer**, not inside QML.

### Example
- Rust UI model: `accent_color`
- Bridge payload: `accentColor`
- QML property: `accentColor`

This keeps:
- Rust internals idiomatic
- QML contracts clean
- bridge responsibility explicit

---

## 6. Current project decision
TileFlow currently uses:
- Rust internal + adapter layers: **snake_case**
- bridge payloads + QML contracts: **camelCase**

This is now the default naming convention for the repository.
