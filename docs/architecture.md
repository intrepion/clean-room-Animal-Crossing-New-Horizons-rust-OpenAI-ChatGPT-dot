# Architecture and decisions

- Shared Rust workspace and lockfile; deterministic fixed 60 Hz authoritative simulation, integer millimetres, seeded procedural terrain, and platform-independent commands. Rendering cannot mutate the simulation except through explicit commands.
- Browser: Astro generates static HTML and loads a small dependency-free Rust WASM ABI. Canvas projection is an original prototype for the camera experience; migrate toward a true 3D camera, occlusion, lighting, and draw batching as validated. Input is keyboard, gamepad, and touch; native layouts must be tested separately.
- Desktop target: winit and raw wgpu, with shared world geometry and simulation, original UI, no game engine, no desktop web view.
- iOS target: Swift and Metal; Android target: Kotlin, with a native rendering surface. Both use the Rust shared engine through bounded bridges.
- Offline-first saves; initially local and versioned, later atomic recovery and deterministic replay; optional Axum/ConnectRPC service with SQLite, explicit account and household authorization if multiplayer is developed. No mandatory network or cloud resource.
- Verification: per-component line/branch regression gates, property tests (including bounded input and seed/replay), browser end-to-end at localhost and Pages base, pinned CI actions, audits, future mutation/visual and release performance gates.
- No copied assets, titles, characters, maps, dialogue, proprietary files, or recognizable music. Functionality is based on independently implemented public observable mechanics, not reverse engineering binaries or protected resources. No exact parity claim without direct behavioral evidence.
- A milestone is one distinct functioning tested change, not a version-only bump. Build branch until v0.1024, then exact-head PR CI and regular merge, Pages verification, and verified releases.
