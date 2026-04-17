use app_launch_bridge::list_mock_apps;

#[path = "../src/ui_adapter.rs"]
mod ui_adapter;
#[path = "../src/ui_bridge.rs"]
mod ui_bridge;
#[path = "../src/ui_events.rs"]
mod ui_events;
#[path = "../src/runtime_bridge.rs"]
mod runtime_bridge;

#[test]
fn qml_bridge_apps_include_bootstrap_payload_for_qml_contract() {
    let apps = list_mock_apps();
    let ui_apps = ui_adapter::build_ui_apps(&apps);
    let bridge_apps = ui_bridge::to_bridge_apps(&ui_apps);

    assert_eq!(bridge_apps.len(), ui_apps.len());

    let weather = bridge_apps
        .iter()
        .find(|app| app.id == "app-1")
        .expect("expected app-1 in bridge payload");

    assert_eq!(weather.packageName, "com.example.weather");
    assert_eq!(weather.label, "Weather");
}

#[test]
fn qml_bridge_app_payload_exposes_open_event_fields() {
    let apps = list_mock_apps();
    let ui_apps = ui_adapter::build_ui_apps(&apps);
    let bridge_apps = ui_bridge::to_bridge_apps(&ui_apps);

    let weather = bridge_apps
        .iter()
        .find(|app| app.id == "app-1")
        .expect("expected app-1 in bridge payload");

    assert_eq!(weather.onClickEvent, "launch-app");
    assert_eq!(weather.onClickTarget, "com.example.weather");
}

#[test]
fn rust_event_handler_accepts_launch_app_event() {
    let event = ui_events::UiBridgeEvent::new("launch-app", "com.example.weather");
    let outcome = ui_events::handle_bridge_event(&event);

    assert_eq!(outcome.status, "accepted");
    assert_eq!(outcome.action, "launch-app");
    assert_eq!(outcome.target, "com.example.weather");
}

#[test]
fn rust_event_handler_rejects_unknown_app_event() {
    let event = ui_events::UiBridgeEvent::new("noop", "com.example.weather");
    let outcome = ui_events::handle_bridge_event(&event);

    assert_eq!(outcome.status, "ignored");
    assert_eq!(outcome.action, "unhandled-app-event");
    assert_eq!(outcome.target, "com.example.weather");
}

#[test]
fn runtime_bridge_dispatches_app_payload_into_rust_handler() {
    let apps = list_mock_apps();
    let ui_apps = ui_adapter::build_ui_apps(&apps);
    let bridge_apps = ui_bridge::to_bridge_apps(&ui_apps);
    let weather = bridge_apps
        .iter()
        .find(|app| app.id == "app-1")
        .expect("expected app-1 in bridge payload");

    let outcome = runtime_bridge::dispatch_app_click(weather);

    assert_eq!(outcome.status, "accepted");
    assert_eq!(outcome.action, "launch-app");
    assert_eq!(outcome.target, "com.example.weather");
}

#[test]
fn runtime_bridge_dispatches_live_qml_event_strings() {
    let outcome = runtime_bridge::dispatch_qml_bridge_event("launch-app", "com.example.weather");

    assert_eq!(outcome.status, "accepted");
    assert_eq!(outcome.action, "launch-app");
    assert_eq!(outcome.target, "com.example.weather");
}
