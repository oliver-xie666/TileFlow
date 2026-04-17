# UI Integration Notes

## Goal
Move TileFlow from terminal-only placeholder wiring toward a visible UI demo.

## Current UI state
### Home Shell
- `HomeShell.qml` now acts like a visible shell container
- can toggle between Home view and App Grid view
- uses a `Loader` to switch visible pages

### Home tiles
- `HomeTilesPage.qml` renders a dashboard-like placeholder tile layout
- tiles now include title, subtitle, and accent strip

### App Grid
- `AppGrid.qml` renders a more realistic app list surface
- includes a fake search field and multiple mock app rows
- each row has an Open button placeholder

## What is still missing
- Rust-side data is not yet injected into QML
- Open buttons do not yet call real Rust launch hooks
- Home tile content is still static QML mock data

## Recommended next step
1. choose a Rust↔QML bridge strategy
2. expose tile data as a model to QML
3. expose app metadata as a model to QML
4. wire button clicks to mocked bridge actions
