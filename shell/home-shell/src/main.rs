//! TileFlow Home Shell bootstrap entry
//!
//! This is the first real integration point between Home Shell and Tile Engine.
//! For now it loads mocked tiles, converts them into UI-facing models,
//! converts them again into bridge-facing payloads, and runs semantic
//! Rust-side event handling through the temporary runtime adapter.

mod runtime_bridge;
mod ui_adapter;
mod ui_bridge;
mod ui_events;

use runtime_bridge::dispatch_tile_click;
use tile_engine::{layout::mock_layout, mock_tiles};
use ui_adapter::build_ui_tiles;
use ui_bridge::to_bridge_tiles;

fn main() {
    let tiles = mock_tiles();
    let positions = mock_layout(&tiles);
    let ui_tiles = build_ui_tiles(&tiles, &positions);
    let bridge_tiles = to_bridge_tiles(&ui_tiles);

    println!("TileFlow Home Shell bootstrap placeholder");
    println!("Loaded {} mock tiles", tiles.len());
    println!("Built {} UI tile models", ui_tiles.len());
    println!("Built {} bridge tile payloads", bridge_tiles.len());

    for tile in &bridge_tiles {
        println!(
            "bridge_tile id={} title={} subtitle={} size={} row={} column={} accentColor={} onClickEvent={} onClickTarget={}",
            tile.id,
            tile.title,
            tile.subtitle,
            tile.size,
            tile.row,
            tile.column,
            tile.accentColor,
            tile.onClickEvent,
            tile.onClickTarget
        );
    }

    if let Some(apps_tile) = bridge_tiles.iter().find(|tile| tile.id == "apps") {
        let outcome = dispatch_tile_click(apps_tile);

        println!(
            "bridge_event status={} action={} target={}",
            outcome.status, outcome.action, outcome.target
        );
    }

    println!("Next step: connect QML bridgeEvent(...) to runtime_bridge::dispatch_tile_click(...).");
}
