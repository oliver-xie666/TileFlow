use tile_engine::{
    layout::mock_layout,
    mock_tiles,
};

#[path = "../src/ui_adapter.rs"]
mod ui_adapter;
#[path = "../src/ui_bridge.rs"]
mod ui_bridge;
#[path = "../src/ui_events.rs"]
mod ui_events;
#[path = "../src/runtime_bridge.rs"]
mod runtime_bridge;

#[test]
fn qml_bridge_tiles_include_bootstrap_payload_for_qml_contract() {
    let tiles = mock_tiles();
    let positions = mock_layout(&tiles);
    let ui_tiles = ui_adapter::build_ui_tiles(&tiles, &positions);
    let bridge_tiles = ui_bridge::to_bridge_tiles(&ui_tiles);

    assert_eq!(bridge_tiles.len(), ui_tiles.len());

    let apps_tile = bridge_tiles
        .iter()
        .find(|tile| tile.id == "apps")
        .expect("expected apps tile in bridge payload");

    assert_eq!(apps_tile.title, "Apps");
    assert_eq!(apps_tile.subtitle, "Open app grid");
    assert_eq!(apps_tile.size, "S");
    assert_eq!(apps_tile.row, 1);
    assert_eq!(apps_tile.column, 1);
    assert_eq!(apps_tile.accentColor, "#f59e0b");
}

#[test]
fn qml_bridge_tile_payload_exposes_click_event_fields() {
    let tiles = mock_tiles();
    let positions = mock_layout(&tiles);
    let ui_tiles = ui_adapter::build_ui_tiles(&tiles, &positions);
    let bridge_tiles = ui_bridge::to_bridge_tiles(&ui_tiles);

    let apps_tile = bridge_tiles
        .iter()
        .find(|tile| tile.id == "apps")
        .expect("expected apps tile in bridge payload");

    assert_eq!(apps_tile.onClickEvent, "open-app-grid");
    assert_eq!(apps_tile.onClickTarget, "app-grid");
}

#[test]
fn rust_event_handler_accepts_open_app_grid_event() {
    let event = ui_events::UiBridgeEvent::new("open-app-grid", "app-grid");
    let outcome = ui_events::handle_bridge_event(&event);

    assert_eq!(outcome.status, "accepted");
    assert_eq!(outcome.action, "navigate-app-grid");
    assert_eq!(outcome.target, "app-grid");
}

#[test]
fn rust_event_handler_rejects_unknown_tile_event() {
    let event = ui_events::UiBridgeEvent::new("mystery-event", "weather");
    let outcome = ui_events::handle_bridge_event(&event);

    assert_eq!(outcome.status, "ignored");
    assert_eq!(outcome.action, "unhandled-home-event");
    assert_eq!(outcome.target, "weather");
}

#[test]
fn runtime_bridge_dispatches_tile_payload_into_rust_handler() {
    let tiles = mock_tiles();
    let positions = mock_layout(&tiles);
    let ui_tiles = ui_adapter::build_ui_tiles(&tiles, &positions);
    let bridge_tiles = ui_bridge::to_bridge_tiles(&ui_tiles);
    let apps_tile = bridge_tiles
        .iter()
        .find(|tile| tile.id == "apps")
        .expect("expected apps tile in bridge payload");

    let outcome = runtime_bridge::dispatch_tile_click(apps_tile);

    assert_eq!(outcome.status, "accepted");
    assert_eq!(outcome.action, "navigate-app-grid");
    assert_eq!(outcome.target, "app-grid");
}

#[test]
fn runtime_bridge_dispatches_live_qml_event_strings() {
    let outcome = runtime_bridge::dispatch_qml_bridge_event("open-app-grid", "app-grid");

    assert_eq!(outcome.status, "accepted");
    assert_eq!(outcome.action, "navigate-app-grid");
    assert_eq!(outcome.target, "app-grid");
}
