# Running the App Grid placeholder

## Goal
Run the current Rust-side App Grid placeholder and verify that it can read data from App Launch Bridge.

## Command
From repository root:

```bash
cargo run -p app-grid
```

## Expected output
- a bootstrap message
- count of mock apps
- app id/package/label printed to stdout
- a mock launch request message

## Current limitation
This does not yet launch the QML UI and does not call a real Android runtime.
