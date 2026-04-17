# Home Shell Module

## Purpose
This module contains the first executable placeholder for the TileFlow home shell.

The goal is **not** to implement the full system yet. The goal is to establish:
- module boundaries
- basic file layout
- startup path for the shell layer
- a place to grow UI code later

## Suggested next steps
1. Pick the first UI stack entry point.
2. Add a minimal launcher/home container.
3. Render a static title + placeholder tile grid.
4. Connect to Tile Engine once the layout API exists.

## Candidate file layout
- `main.rs` or `main.cpp`
- `HomeShell.qml`
- `components/`
- `state/`
- `README.md`

## Scope for first demo
- Render a basic home surface
- Show placeholder tile blocks
- Leave app launching to App Launch Bridge integration later
