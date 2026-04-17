use crate::models::TileModel;

#[derive(Debug, Clone)]
pub struct TilePosition {
    pub id: String,
    pub row: usize,
    pub column: usize,
}

pub fn mock_layout(tiles: &[TileModel]) -> Vec<TilePosition> {
    tiles
        .iter()
        .enumerate()
        .map(|(index, tile)| TilePosition {
            id: tile.id.clone(),
            row: index / 2,
            column: index % 2,
        })
        .collect()
}
