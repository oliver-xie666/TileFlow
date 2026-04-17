# Demo Status

## Current repository state
TileFlow has moved beyond pure planning documents and now includes:
- documentation hub
- roadmap and issue backlog
- repository structure skeleton
- placeholder Rust workspace
- first module integration paths

## Working code-side integration paths
### 1. Home Shell → Tile Engine
Current status:
- `home-shell` depends on `tile-engine`
- `home-shell` calls `mock_tiles()`
- `home-shell` calls `mock_layout()`
- layout data is printed to stdout

### 2. App Grid → App Launch Bridge
Current status:
- `app-grid` depends on `app-launch-bridge`
- `app-grid` calls `list_mock_apps()`
- app metadata is printed to stdout
- `app-grid` simulates a mock `launch_app()` call

## What is real already
- Rust workspace structure exists
- crates can be reasoned about as modules
- module boundaries are beginning to stabilize
- shell-side and bridge-side contracts are documented

## What is still placeholder
- no real QML runtime boot yet
- no real Android runtime integration yet
- no real device bring-up yet
- no real tile rendering from Rust into QML yet
- no real app launch through Android runtime yet

## Next sensible milestone
### Milestone: first visible local demo
To reach the next meaningful demo, focus on:
1. loading QML from a real shell entry
2. rendering a visible home shell window
3. rendering static tile data in UI
4. rendering static app list data in UI
5. keeping Rust-side mock data as the first backend

## Recommended next implementation order
1. make Home Shell render a visible QML scene
2. connect placeholder tile data into the UI path
3. make App Grid render its QML scene
4. expose mocked app metadata to the UI layer
5. only after that, begin real Android runtime wiring
