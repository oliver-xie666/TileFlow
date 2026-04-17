# Running TileFlow placeholders

## Current runnable targets
From repository root:

### Home Shell
```bash
cargo run -p home-shell
```

What it does now:
- loads mocked tile data from `tile-engine`
- computes mocked layout positions
- prints tile layout data to stdout

### App Grid
```bash
cargo run -p app-grid
```

What it does now:
- loads mocked app data from `app-launch-bridge`
- prints app metadata to stdout
- simulates a mock launch for the first app

## Not runnable yet
These parts are still placeholders:
- real QML boot integration
- real Android runtime integration
- real device/runtime demo

## Recommended use right now
Use these commands only to verify module wiring and workspace structure.
