# TileFlow OS

> A custom mobile operating system with a native host experience and Android app compatibility runtime.

## Vision
TileFlow OS is not an Android skin and not a fully isolated new ecosystem. It is a **custom host system + Android compatibility subsystem** approach:
- A custom home shell, motion system, tiles, notifications, task switcher, and settings
- Android app support through a compatibility runtime
- A bridge layer that maps notifications, permissions, files, share actions, and surfaces into one unified system experience

## Core Ideas
- **Custom Host OS**: the user should feel a new system, not Android with a theme
- **Android Compatibility**: preserve app ecosystem as much as possible
- **Live Tiles**: high-density, glanceable information on the home screen
- **Unified Motion**: system-level transitions with strong consistency and continuity

## Architecture
- UX Shell
- Host OS Core
- Integration Layer
- Android Compatibility Runtime
- Linux Platform Layer

See:
- `02-architecture/system-architecture.md`
- `02-architecture/module-architecture.md`
- `02-architecture/flow-diagrams-mermaid.md`

## Current Documentation
### Overview
- `01-overview/project-overview.md`
- `01-overview/solution-summary.md`

### Product
- `03-product/system-design-v0.1.md`
- `03-product/prd-technical-spec-v0.2.md`
- `03-product/product-positioning.md`

### Technology
- `04-technology/technology-stack.md`
- `04-technology/programming-languages.md`
- `04-technology/team-roles.md`

### Roadmap
- `05-roadmap/mvp-priority-roadmap.md`
- `05-roadmap/six-month-roadmap.md`
- `05-roadmap/weekly-plan-24-weeks.md`
- `05-roadmap/milestone-board-template.md`
- `05-roadmap/issue-backlog.md`

### Reference
- `06-reference/feature-list.md`
- `06-reference/risks-and-mitigations.md`
- `06-reference/design-principles.md`
- `06-reference/project-structure.md`
- `06-reference/MOTION-SPEC.md`
- `06-reference/TILE-SPEC.md`
- `06-reference/DEVICE-SELECTION.md`

### Execution
- `TASKS.md`
- `BOOTSTRAP-PLAN.md`
- `ROADMAP-KANBAN-IMPORT.csv`

## Alpha Goal
Build a single-device alpha that proves:
1. the host OS interaction model works,
2. Android apps can be integrated naturally,
3. live tiles + motion can become the core differentiator.

## Suggested Stack
- Rust
- C++
- QML / Qt
- Java / Kotlin
- Linux platform stack

## Status
Documentation, planning, and repository bootstrap phase.
