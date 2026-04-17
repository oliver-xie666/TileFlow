# Home Shell bootstrap notes

## Immediate bootstrap target
Create the smallest possible shell entry that can later host:
- tile grid
- app grid entry
- notification summary region

## Recommended first files
- `shell/home-shell/src/main.rs` or `main.cpp`
- `shell/home-shell/ui/HomeShell.qml`
- `shell/home-shell/ui/components/PlaceholderTile.qml`

## Minimal behavior
- open a window or root surface
- render a title: TileFlow
- render 4 placeholder tiles
- expose a fake button or action to enter App Grid later
