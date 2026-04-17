# Tile Engine Module

## Purpose
This module contains the first executable placeholder for the Tile Engine.

The first version should only care about:
- grid layout rules
- tile sizing
- tile data model placeholders
- future drag/reorder hooks

## Suggested next steps
1. Define tile size enums: S / M / L
2. Define a minimal tile model
3. Define a layout API that the home shell can call
4. Return mock tile positions for a static home screen

## Candidate file layout
- `src/lib.rs` or `src/`
- `models/`
- `layout/`
- `templates/`
- `README.md`

## Scope for first demo
- Return a static arrangement of 4-8 placeholder tiles
- No live data yet
- No drag/reorder yet
