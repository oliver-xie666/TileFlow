# App Launch Bridge bootstrap notes

## Immediate bootstrap target
Create a mocked bridge that the App Grid can call before Android runtime integration is complete.

## Recommended first files
- `bridge/app-launch-bridge/src/lib.rs`
- `bridge/app-launch-bridge/src/metadata.rs`
- `bridge/app-launch-bridge/src/launch.rs`

## Minimal behavior
- define AppMetadata with id, package_name, label
- return a mocked installed app list
- define launch_app(package_name)
- log or print launch intent until runtime wiring exists
