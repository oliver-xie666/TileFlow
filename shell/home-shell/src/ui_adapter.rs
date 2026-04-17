use std::collections::HashMap;

use tile_engine::{
    layout::TilePosition,
    models::{TileModel, TileSize},
};

#[derive(Debug, Clone)]
pub struct UiTileModel {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub size: TileSize,
    pub row: usize,
    pub column: usize,
    pub accent_color: String,
}

pub fn build_ui_tiles(tiles: &[TileModel], positions: &[TilePosition]) -> Vec<UiTileModel> {
    let position_map: HashMap<&str, &TilePosition> = positions
        .iter()
        .map(|position| (position.id.as_str(), position))
        .collect();

    tiles
        .iter()
        .filter_map(|tile| {
            position_map.get(tile.id.as_str()).map(|position| UiTileModel {
                id: tile.id.clone(),
                title: tile.title.clone(),
                subtitle: default_subtitle(&tile.id),
                size: tile.size,
                row: position.row,
                column: position.column,
                accent_color: default_accent_color(&tile.id),
            })
        })
        .collect()
}

fn default_subtitle(tile_id: &str) -> String {
    match tile_id {
        "weather" => "28°C · Clear".to_string(),
        "calendar" => "2 meetings today".to_string(),
        "music" => "Now playing".to_string(),
        "apps" => "Open app grid".to_string(),
        _ => "TileFlow placeholder".to_string(),
    }
}

fn default_accent_color(tile_id: &str) -> String {
    match tile_id {
        "weather" => "#0ea5e9".to_string(),
        "calendar" => "#8b5cf6".to_string(),
        "music" => "#22c55e".to_string(),
        "apps" => "#f59e0b".to_string(),
        _ => "#334155".to_string(),
    }
}
