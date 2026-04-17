//! Temporary runtime adapter between future QML callbacks and the Rust event API.
//!
//! This module is intentionally tiny: when a real Qt/QML integration is chosen,
//! the runtime layer should translate callback arguments into these dispatch calls.

use crate::ui_bridge::UiBridgeTilePayload;
use crate::ui_events::{handle_bridge_event, UiBridgeEvent, UiBridgeEventOutcome};

pub fn dispatch_tile_click(payload: &UiBridgeTilePayload) -> UiBridgeEventOutcome {
    dispatch_qml_bridge_event(&payload.onClickEvent, &payload.onClickTarget)
}

pub fn dispatch_qml_bridge_event(event_name: &str, target: &str) -> UiBridgeEventOutcome {
    let event = UiBridgeEvent::new(event_name, target);
    handle_bridge_event(&event)
}
