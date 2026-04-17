//! Placeholder bridge types for future Rust -> QML exposure.
//!
//! This module still does not implement a real Qt bridge yet.
//! It now defines the first QML-facing event payload shape so the
//! QML side can bind to data and emit semantic click events later.

use crate::ui_adapter::UiTileModel;

#[derive(Debug, Clone)]
pub struct UiBridgeTilePayload {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub size: String,
    pub row: usize,
    pub column: usize,
    pub accentColor: String,
    pub onClickEvent: String,
    pub onClickTarget: String,
}

pub fn to_bridge_tiles(ui_tiles: &[UiTileModel]) -> Vec<UiBridgeTilePayload> {
    ui_tiles
        .iter()
        .map(|tile| UiBridgeTilePayload {
            id: tile.id.clone(),
            title: tile.title.clone(),
            subtitle: tile.subtitle.clone(),
            size: format!("{:?}", tile.size),
            row: tile.row,
            column: tile.column,
            accentColor: tile.accent_color.clone(),
            onClickEvent: default_tile_click_event(&tile.id),
            onClickTarget: default_tile_click_target(&tile.id),
        })
        .collect()
}

fn default_tile_click_event(tile_id: &str) -> String {
    match tile_id {
        "apps" => "open-app-grid".to_string(),
        _ => "noop".to_string(),
    }
}

fn default_tile_click_target(tile_id: &str) -> String {
    match tile_id {
        "apps" => "app-grid".to_string(),
        _ => tile_id.to_string(),
    }
}
