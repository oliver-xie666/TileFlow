//! Placeholder bridge types for future Rust -> QML exposure.
//!
//! This module still does not implement a real Qt bridge yet.
//! It now defines the first QML-facing event payload shape so the
//! QML side can bind to app rows and emit semantic open events later.

use crate::ui_adapter::UiAppModel;

#[derive(Debug, Clone)]
pub struct UiBridgeAppPayload {
    pub id: String,
    pub packageName: String,
    pub label: String,
    pub onClickEvent: String,
    pub onClickTarget: String,
}

pub fn to_bridge_apps(ui_apps: &[UiAppModel]) -> Vec<UiBridgeAppPayload> {
    ui_apps
        .iter()
        .map(|app| UiBridgeAppPayload {
            id: app.id.clone(),
            packageName: app.package_name.clone(),
            label: app.label.clone(),
            onClickEvent: "launch-app".to_string(),
            onClickTarget: app.package_name.clone(),
        })
        .collect()
}
