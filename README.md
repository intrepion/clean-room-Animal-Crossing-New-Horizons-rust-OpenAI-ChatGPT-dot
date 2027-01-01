# Driftwillow

An original, independent cozy island-life simulation. The inspiration is the broad gameplay and control experience of Animal Crossing: New Horizons; this project is not affiliated with Nintendo. No proprietary code, artwork, characters, music, dialogue, or maps are used.

## Play the development prototype

Install the pinned Rust toolchain and Node 26.15.1, checkout `dev/v0.1024`, and run:

```sh
cd web
npm ci
npm run build
node serve-dist.mjs
```

Open http://127.0.0.1:4179/ in a browser. WASD or arrow keys move, Shift runs, and E interacts, and F picks up nearby loose objects. Press Escape or Pause to pause; focus loss pauses and requires explicit resume. Press C or use View to cycle the island, vista, and overhead cameras. A standard gamepad's left stick moves, B runs, A interacts, Y picks up, and right-stick tilt cycles views. Touch controls are available on smaller displays. After the first online load the web app can reload offline. Progress saves locally after movement and gathering; Save island is also available. A damaged save is retained until explicitly replaced. Walk to beach shells and pick them up to collect them. Open Pockets with I or controller X to see collected stacks. Press M to toggle the live north-up island map. The prototype uses original procedural 2.5D art and a following camera, not a final 3D renderer. Camera, input, and gameplay parity are iterative targets, not verified exact matches yet.

## Verification

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cd web
npm run build
npm test
npx playwright install chromium
npm run test:browser
```

For coverage, install compiler-matched LLVM tools for nightly-2026-12-16 and run `python3 scripts/coverage.py` from the repository root. See [architecture](docs/architecture.md), [roadmap](docs/roadmap.md), [progress](docs/progress.md), and [benchmark notes](docs/benchmarks.md).

First consolidated pull request at v0.1024. No public deployment or download until verified on the merged revision. Source is MIT-licensed.
