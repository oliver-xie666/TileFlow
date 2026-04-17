# UI Bridge Options

## Goal
Compare candidate strategies for connecting Rust-side UI models to QML.

---

## Option 1: Rust backend exposes JSON to QML through an intermediate loader
### Shape
- Rust builds `UiTileModel` / `UiAppModel`
- Rust serializes them into JSON
- QML consumes them through a runtime bridge or loader layer

### Pros
- simple mental model
- easy to debug
- easy to inspect data shape
- good for early prototyping

### Cons
- not the most native Qt integration
- extra serialization step
- event/callback flow needs another layer

### Best use
- first visible prototype
- fast iteration

---

## Option 2: Rust provides QObject-like models through a dedicated Qt bridge library
### Shape
- Rust structs are exposed as Qt/QML-consumable models
- QML binds directly to a model object

### Pros
- closer to native Qt data flow
- cleaner long-term model/view structure
- better for dynamic updates

### Cons
- more setup complexity
- stronger coupling to chosen bridge technology
- harder early-stage iteration if architecture is still fluid

### Best use
- after data contracts stabilize
- when UI updates become real-time/dynamic

---

## Option 3: C++ adapter layer between Rust and QML
### Shape
- Rust remains backend/service/core logic
- C++ converts Rust data into Qt-friendly objects/models
- QML consumes C++-exposed models

### Pros
- very natural for Qt/QML ecosystems
- strong separation between Rust backend and QML runtime
- easier if UI runtime becomes more complex

### Cons
- extra language boundary
- more boilerplate
- higher integration overhead for solo prototyping

### Best use
- medium-term architecture
- when Qt becomes the confirmed long-term UI runtime

---

## Recommendation for TileFlow now
### Recommended first step
Use a **prototype-friendly adapter path**:
1. keep Rust UI adapters
2. define QML data contracts
3. add a minimal bridge placeholder layer
4. delay final choice between JSON bridge vs C++ Qt bridge until visible UI prototype pressure reveals the better path

### Practical recommendation
For current phase:
- use Rust adapters as the stable source of UI-facing structs
- treat JSON-like model exposure as the first conceptual bridge
- avoid deep Qt binding complexity too early

---

## Decision for current repo phase
**Chosen temporary direction:**
- UI adapter structs in Rust
- QML data contracts documented
- minimal bridge placeholder code added
- real runtime bridge implementation deferred
