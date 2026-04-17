//! TileFlow App Grid bootstrap entry
//!
//! This is the first real integration point between App Grid and
//! App Launch Bridge. For now it loads mocked app metadata, converts it
//! into UI-facing models, converts those into bridge-facing payloads,
//! prints them, simulates a mock launch request, and runs semantic
//! Rust-side event handling through the temporary runtime adapter.

mod runtime_bridge;
mod ui_adapter;
mod ui_bridge;
mod ui_events;

use app_launch_bridge::{launch_app, list_mock_apps};
use runtime_bridge::dispatch_app_click;
use ui_adapter::build_ui_apps;
use ui_bridge::to_bridge_apps;

fn main() {
    let apps = list_mock_apps();
    let ui_apps = build_ui_apps(&apps);
    let bridge_apps = to_bridge_apps(&ui_apps);

    println!("TileFlow App Grid bootstrap placeholder");
    println!("Loaded {} mock apps", apps.len());
    println!("Built {} UI app models", ui_apps.len());
    println!("Built {} bridge app payloads", bridge_apps.len());

    for app in &bridge_apps {
        println!(
            "bridge_app id={} packageName={} label={} onClickEvent={} onClickTarget={}",
            app.id, app.packageName, app.label, app.onClickEvent, app.onClickTarget
        );
    }

    if let Some(first_app) = bridge_apps.first() {
        let outcome = dispatch_app_click(first_app);

        println!(
            "bridge_event status={} action={} target={}",
            outcome.status, outcome.action, outcome.target
        );

        println!("Simulating launch for first app: {}", first_app.label);
        launch_app(&first_app.packageName);
    }

    println!("Next step: connect AppGrid.qml bridgeEvent(...) to runtime_bridge::dispatch_app_click(...).");
}
