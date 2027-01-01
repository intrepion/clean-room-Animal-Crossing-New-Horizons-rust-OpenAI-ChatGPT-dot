# Benchmark policy

Use fixed seeds and input traces, fixed 60 Hz ticks, uninstrumented release builds, and separate full browser frame-time measurements. Record CPU, GPU, memory, p50/p95/p99 frame times, startup, artifact size, and dependency counts per client with exact architecture and source commit. Do not treat headless timing as hardware measurements. Compare on the same display and runtime; regression thresholds require a representative baseline.

v0.1.0 initial dependency-free Rust engine plus WASM bridge. Local WASM size and test evidence are in progress.md. Performance and physical-device measurements are not yet established.

## Native offscreen release workload

Run `cargo build --release --locked -p driftwillow-desktop --features native` and then `target/release/driftwillow --benchmark-native`. The seed-42 synthetic island uses a 1280×720 render target, fixed noon civil time, alternating 24-tick movement directions, cached scene geometry, and the same HUD and renderer as the app. Exclude 32 warm-up frames; report 240 serial frame samples, exact nearest-rank median/p95/p99/max in microseconds. CPU encode/submit and wall-clock command completion are measured separately. Record backend/device type, executable bytes, terrain/actor/HUD vertices, and Linux RSS/high-water mark. The final target is read back to assert a nonblank rendered image. This is not GPU timestamp, input latency, physical display presentation, or vsync measurement.

For repeated Unix runs with process CPU and child RSS, use `python3 scripts/native-benchmark.py --runs 3`. Process CPU can exceed 100% when worker threads run in parallel. This includes setup and readback; do not confuse with GPU utilization.

### v0.123.0 baseline, Omarchy Linux ARM64 (2027-01-01)

Actual uninstrumented optimized executable: 6,167,160 bytes; wgpu GL integrated GPU; 1280×720, 67 opaque colors, 16,080 terrain vertices, 432 actor vertices, and 6,942 HUD vertices. Three separate process runs (all samples in microseconds):

| Run | CPU encode/submit median / p95 / p99 / max | Completion wall median / p95 / p99 / max | Peak RSS (KiB) | CPU process % (whole run) |
| --- | --- | --- | ---: | ---: |
| 1 | 86 / 158 / 257 / 861 | 443 / 2,017 / 2,287 / 2,735 | 97,136 | 31.22 |
| 2 | 88 / 162 / 336 / 821 | 445 / 1,866 / 2,310 / 2,453 | 97,200 | 32.33 |
| 3 | 113 / 244 / 694 / 981 | 640 / 2,394 / 2,709 / 2,794 | 97,216 | 29.73 |

Elapsed whole-process time was 0.233–0.304 seconds. These are offscreen serial command completion metrics on this particular host, not GPU timer queries, GPU utilization, physical display latency, or a universal frame-rate promise.

## Native mobile shared-engine release workload

Run bash scripts/benchmark-mobile.sh on Linux or macOS. A seed-42 world advances 6,000 fixed steps per run with alternating 60-tick directions, checks the pinned geometry revision, and obtains the coherent portrait camera packet on every tick. Three repetitions require exactly zero mesh replacement during this synthetic walking trace. Record initialization, nearest-rank CPU wall median/p95/p99/max per tick+camera+mesh observation, peak process RSS, release library bytes, and the regular Rust dependency graph. No GPU render, physical phone, simulated frame latency, or browser-vsync interpretation is implied.

Preliminary v0.158.0 Omarchy ARM64 benchmark (uninstrumented native release, 18,000 total ticks): 0 geometry replacements, 366,912 terrain and 10,368 actor bytes, initial geometry generation 135-161 microseconds, median 0.167 microseconds and p99 0.209 microseconds per tick/camera/mesh check (preliminary percentile implementation), peak RSS 2,064 KiB, shared native library 464,960 bytes. Re-run the checked-in script on the new exact source for comparable percentiles and dependency graph; timing is host-specific and not a universal regression threshold.


### Reviewed mobile actions

The same release C harness also uses genuine saved-island fixtures: 32 warm-up and 512 measured iterations of reversible chest withdrawal/deposit (including a rejected stale quote), read-only portable backup inspection plus stale restore, and authorized cottage wallpaper/outfit changes. Report p50/p95/p99/max monotonic CPU wall time and process peak RSS. Chest operations must leave the canonical snapshot exactly unchanged after inverse transfer and must not replace any mesh; wallpaper may replace only terrain, and outfit may replace only the actor. Backup review must leave the current bytes untouched. The semantic assertions are regression gates; timing is machine-specific, not a promise of physical GPU latency or phone frame rate.


### Native mobile GLES offscreen completion

On Linux with EGL/GLES3 development libraries, run bash scripts/benchmark-mobile-gles.sh. The same original mobile shader and genuine seed-42 island/cottage geometry render into a 480×720 pbuffer. The normal readback assertions still verify terrain, avatar, movement, camera changes, and cottage. Measure 240 serial frames per scene after 32 warm-up frames, report CPU submit duration and full wall completion with glFinish, p50/p95/p99/max, renderer name, vertex counts, and process peak RSS. Software rendering is reported as software, not hardware GPU performance. This is not GPU timestamps, GPU utilization, display presentation, input latency, or physical phone performance.
