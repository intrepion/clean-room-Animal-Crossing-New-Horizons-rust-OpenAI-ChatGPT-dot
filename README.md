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

Build or run the raw-wgpu/winit graphical client on a supported desktop (Linux requires libudev development headers, such as libudev-dev on Debian/Ubuntu):

```sh
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow
# Offscreen-only GPU verification (no window):
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow -- --render-test
# Enumerate controller availability without opening a window:
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow -- --controller-probe
# Check the detected local civil clock without opening a window:
cargo run --locked -p driftwillow-desktop --features native --bin driftwillow -- --clock-test
```

The native preview uses the same authoritative world, local civil time, seasonal lighting, separate outdoor and cottage cameras, and original simplified geometry.

| Key | Action |
| --- | --- |
| WASD / arrows, Shift | Move, run |
| E / F | Context action (including neighbor conversations and expanded home chest) / pick up |
| Q / X | Cycle owned tools |
| P / 1, 2, 3 | Toggle landscape mode / earth, stone, or boardwalk (permit required) |
| C | Change outdoor camera |
| I / J | Pockets / field journal and milestones |
| M / D-pad up | Open read-only 32×32 island atlas outdoors; arrows inspect, M/Esc/back closes |
| B / T / U | Workbench / reviewed trade / island improvements (face the cottage) |
| Arrows, Enter, Space, Tab | Navigate prompts, equip/place/plant a selected pocket item, mark trade rows, claim earned stamps, donate one specimen at the counter, and switch journal pages as labeled |
| R / V / O / G | Indoors: change furniture arrangement, owned decor, owned outfit, or woven rug pattern |
| Y | Arrange owned rug indoors: arrows move, Tab rotates, Space stows, Page Up centers, Enter applies, Esc cancels |
| K | Arrange owned cedar side table indoors: arrows select, Space stows, Page Up centers, Enter applies, Esc cancels |
| Z | Arrange owned window seat: arrows select, Tab rotates, Space stows, Enter applies, Esc cancels |
| N | Saltroot market at the cottage counter: Tab reviews, arrows select count, Enter confirms |
| L | Facing an empty garden bed: choose an available dawnbell seed strain |
| H | Facing the expanded cottage: review and apply a free roof finish |
| F2 | Open daily island care; Tab reviews the current day and Enter claims earned reward |
| F3 | Review cedar fence target; choose orientation or lift, then Enter to apply |
| F4 | Read island postcards by the cottage counter; arrows select, Enter marks read |
| Escape | Close a menu, pause, or resume |
| F5 / F12 | Save / export a separate draft |

Browser pads must report Standard Gamepad mapping. These are positional fixtures, not physical-controller validation.
Browser controllers (Standard Gamepad API): choose Switch-style or Xbox-style in the explorer panel. D-pad up opens the atlas outdoors, Select opens the journal, and Start pauses/resumes. In gameplay dialogs, D-pad moves focus (or inspects atlas tiles), the configured interact button confirms, and Back/Pockets/Start closes. Portable backup and photo file operations remain deliberate pointer/keyboard choices; controller input may close them.

## Native mobile bridge development

The mobile adapters own independent Rust island sessions. They expose deterministic movement, clock, pockets, recipes, context actions, token-owned net gestures, and portable saved bytes. Both use the shared native 3D scene and camera packets, rather than duplicating game logic or using a WebView.

The host checks exercise actual C static/dynamic linking, Swift, and Kotlin/JNI:

```sh
bash scripts/test-mobile-abi.sh
bash scripts/test-mobile-swift.sh
bash scripts/test-mobile-kotlin.sh
```

The Swift and Kotlin bridge checks need their corresponding local compilers; the Kotlin host uses a JDK with JNI headers. Vertex snapshots are bounded, revision-token-owned, and copied into caller-owned Swift Data or direct Kotlin ByteBuffer storage. Motion updates the shared camera separately. This is host evidence for the native bridges, not yet an installable iOS or Android application or physical GPU/device validation.

### Native Android app candidate

A native Kotlin Activity and GLSurfaceView use the original GLES shader and shared Rust session: directional touch controls, positional gamepad inputs, native pockets, one-shot actions, pause, and private local islands. The application requests no network permissions.

On an x64 Linux or supported Mac host with an already-installed and accepted Android SDK (API 37, build tools 36.0.0, NDK r30 LTS revision 30.0.16248370), JDK 17, Gradle 9.6.0, and Rust Android targets, run:

```sh
bash scripts/build-android.sh
```

The scoped hosted Android assembly workflow validates debug APK packaging for arm64-v8a and x86_64; it does not publish or sign a release. Physical phone/gamepad testing remains separate. Android SDK compilation is not available on the Omarchy ARM64 machine; the native host bridge and GLES rehearsal remain local.

### Native iOS app candidate

The SwiftUI and MetalKit client uses the shared Rust simulation, rolling camera, and original Metal shader with separate cached terrain/avatar buffers. Touch and standard controller inputs use the shared native profiles. App-only saves are atomic and retain an unreadable prior save.

On an approved Apple Xcode host with the Rust iOS target and iPhoneOS SDK, run:

```sh
bash scripts/build-ios.sh
```

The hosted Intel Mac workflow compiles an unsigned arm64 application bundle and shader for verification; it does not sign or distribute an IPA. Physical iPhone, iPad, and controller verification is separate.

## Optional local island-save service

The game never needs this process for offline play. If you want to run the separately compiled local service, provide a new random 32-byte hex token (64 lowercase hex characters) and a local database path. For example, in a shell with OpenSSL installed:

```sh
export DRIFTWILLOW_LOCAL_TOKEN="$(openssl rand -hex 32)"
cargo run --release --locked -p driftwillow-server --features rpc -- ./island.sqlite 8765
```

It listens only on `127.0.0.1`. Use port `0` to choose an ephemeral port. The original ConnectRPC schema is in `crates/server/proto/island.proto`; the local GetIsland and PutIsland procedures require the corresponding bearer token, and PutIsland requires the expected revision (zero creates an absent slot). There is no public account system, hosted deployment, or automatic client synchronization yet. Stop the process when finished, keep the token private, and unset the environment variable after use.
