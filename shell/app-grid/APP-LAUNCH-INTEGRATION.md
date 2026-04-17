# App Grid ↔ App Launch Bridge integration notes

## Goal
Define the smallest possible contract between App Grid and App Launch Bridge.

## Current approach
For the first demo, App Grid only needs:
1. a list of installed apps
2. each app's label
3. each app's package name
4. a later path to send a launch request

## Proposed contract
### Input from App Launch Bridge
- `Vec<AppMetadata>`

### Data needed by App Grid
- app id
- package name
- label

## First integration strategy
1. App Launch Bridge provides `list_mock_apps()`
2. App Grid reads the mocked app list
3. App Grid maps the result into simple UI rows/cards
4. Later, click actions call `launch_app(package_name)`

## Why this is enough for now
- keeps app browsing separate from actual runtime wiring
- provides a clear contract for UI development
- allows the module to evolve from static demo to real bridge-backed list
