//! Semantic event receiver for future QML -> Rust bridge callbacks.
//!
//! The runtime bridge is not wired yet. This module defines the stable Rust-side
//! event API that future Qt/QML integration code should call into.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiBridgeEvent {
    pub event_name: String,
    pub target: String,
}

impl UiBridgeEvent {
    pub fn new(event_name: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            event_name: event_name.into(),
            target: target.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiBridgeEventOutcome {
    pub status: String,
    pub action: String,
    pub target: String,
}

impl UiBridgeEventOutcome {
    fn accepted(action: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            status: "accepted".to_string(),
            action: action.into(),
            target: target.into(),
        }
    }

    fn ignored(action: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            status: "ignored".to_string(),
            action: action.into(),
            target: target.into(),
        }
    }
}

pub fn handle_bridge_event(event: &UiBridgeEvent) -> UiBridgeEventOutcome {
    match event.event_name.as_str() {
        "open-app-grid" if event.target == "app-grid" => {
            UiBridgeEventOutcome::accepted("navigate-app-grid", event.target.clone())
        }
        _ => UiBridgeEventOutcome::ignored("unhandled-home-event", event.target.clone()),
    }
}
