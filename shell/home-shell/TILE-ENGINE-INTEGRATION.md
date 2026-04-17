# Home Shell ↔ Tile Engine integration notes

## Goal
Define the smallest possible contract between Home Shell and Tile Engine.

## Current approach
For the first demo, Home Shell does not need full engine ownership. It only needs:
1. a list of tiles
2. each tile's size
3. a basic grid position

## Proposed contract
### Input from Tile Engine
- `Vec<TileModel>`
- `Vec<TilePosition>`

### Data needed by Home Shell
- tile id
- title
- size (S/M/L)
- row
- column

## First integration strategy
1. Tile Engine provides `mock_tiles()`
2. Tile Engine provides `mock_layout(&tiles)`
3. Home Shell converts the result into UI models
4. QML renders placeholder tiles based on those models

## Why this is enough for now
- keeps the engine boundary clear
- avoids locking into a final UI runtime too early
- gives a real path toward static tile rendering before drag/reorder/live updates
