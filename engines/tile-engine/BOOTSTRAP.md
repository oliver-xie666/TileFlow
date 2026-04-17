# Tile Engine bootstrap notes

## Immediate bootstrap target
Build the smallest layout provider the Home Shell can consume.

## Recommended first files
- `engines/tile-engine/src/lib.rs`
- `engines/tile-engine/src/models.rs`
- `engines/tile-engine/src/layout.rs`

## Minimal behavior
- define TileSize: S, M, L
- define TileModel with id, title, size
- define a function that returns mock tiles
- define a function that returns mock grid positions
