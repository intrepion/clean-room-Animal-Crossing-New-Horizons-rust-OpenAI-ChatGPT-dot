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

Open http://127.0.0.1:4179/ in a browser. The current branch is a playable work-in-progress, not a finished commercial-feature equivalent.

- **Move:** WASD or arrows, Shift to run, E to interact, F to pick up, and Escape to pause. A standard gamepad uses the left stick, B to run, A to interact, Y to pick up, X for pockets, D-pad left/right to cycle tools, and right-stick tilt to change camera. Touch controls appear on smaller displays.
- **Explore:** C changes between island, vista, and overhead cameras; M toggles the live map, I opens the pockets (20 slots initially, expandable to 30), J opens the nature journal and field guide, and H collapses notes. Select **3D preview** for the original depth-tested low-poly outdoor view; the original 2.5D view is available as a fallback and indoors.
- **Island life:** collect shells and branches, craft a twig rod and watering can, fish at the beach, plant and water dawnbells, shake sunpear trees, sell finds at the cottage, greet Alder Finch, and give daily gifts. The island day begins at 05:00 local time, with deterministic seasonal weather, daily shell and branch renewal, and three-day fruit regrowth.
- **Save:** progress is stored locally, with explicit Save island and portable backup/restore. The current browser app allows one cooperating save writer at a time; other tabs can export separate drafts. After the first online load, the web app can reload offline. Focus loss pauses and requires explicit resume; a damaged save is retained until explicitly replaced.

Camera, controls, art, and gameplay are original and iterated independently; exact parity has not been established.

## Native development preview

The native replay adapter can verify deterministic save bytes without a graphics adapter:

```sh
printf 'seed 42\nstep 100 0 1 10\npickup\n' | cargo run --locked -q -p driftwillow-replay
```

Build or run the initial raw-wgpu/winit graphical client on a supported desktop:

```sh
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow
# Offscreen-only GPU verification (no window):
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow -- --render-test
# Check the detected local civil clock without opening a window:
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow -- --clock-test
```

The native preview uses the shared world, a fixed-seed island with local civil time and seasonal lighting, a rolling-ground camera, original simplified geometry, WASD/arrows and Shift, E for tree shaking, F for picking up finds, C to change camera, and Escape to pause/resume. Native progress is saved in the local application-data folder; choose another portable file with `-- --island /path/to/island.driftwillow`, F5 to save, and F12 to export a separate draft. A damaged or locked save is never overwritten. Cottage gameplay, full menus, and settings are not implemented yet; use the web client for the full current game.

## Verification

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo clippy --locked -p driftwillow-desktop --features native --all-targets -- -D warnings
cargo test --locked -p driftwillow-desktop --features native
cd web
npm run build
npm test
npx playwright install chromium
npm run test:browser
```

For coverage, install compiler-matched LLVM tools for nightly-2026-12-16 and run `python3 scripts/coverage.py` from the repository root. See [architecture](docs/architecture.md), [roadmap](docs/roadmap.md), [progress](docs/progress.md), and [benchmark notes](docs/benchmarks.md).

First consolidated pull request at v0.1024. No public deployment or download until verified on the merged revision. Source is MIT-licensed.
