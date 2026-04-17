pub mod layout;
pub mod models;

use models::{TileModel, TileSize};

pub fn mock_tiles() -> Vec<TileModel> {
    vec![
        TileModel::new("weather", "Weather", TileSize::M),
        TileModel::new("calendar", "Calendar", TileSize::M),
        TileModel::new("music", "Music", TileSize::M),
        TileModel::new("apps", "Apps", TileSize::S),
    ]
}
