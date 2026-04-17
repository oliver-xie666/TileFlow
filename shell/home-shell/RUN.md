# Running the Home Shell placeholder

## Goal
Run the current Rust-side Home Shell placeholder and verify that it can read data from Tile Engine.

## Command
From repository root:

```bash
cargo run -p home-shell
```

## Expected output
- a bootstrap message
- count of mock tiles
- tile row/column positions printed to stdout

## Current limitation
This does not yet launch the QML UI. It only verifies Rust-side module wiring.
