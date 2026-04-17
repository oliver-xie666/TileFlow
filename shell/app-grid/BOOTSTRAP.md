# App Grid bootstrap notes

## Immediate bootstrap target
Create the smallest app list surface that can later consume App Launch Bridge data.

## Recommended first files
- `shell/app-grid/ui/AppGrid.qml`
- `shell/app-grid/README.md`
- future: `shell/app-grid/src/` if Rust-side orchestration is needed

## Minimal behavior
- render a static list of app names
- later replace mock data with `list_mock_apps()` results
- later forward click actions to `launch_app(package_name)`
