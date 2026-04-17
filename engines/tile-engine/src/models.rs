#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileSize {
    S,
    M,
    L,
}

#[derive(Debug, Clone)]
pub struct TileModel {
    pub id: String,
    pub title: String,
    pub size: TileSize,
}

impl TileModel {
    pub fn new(id: &str, title: &str, size: TileSize) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            size,
        }
    }
}
