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

#### Recorded native action and GLES results, Jan 1, 2027

Serial, uninstrumented ARM64 Linux release builds, Rust 1.100.1. Original action workload source `a1c4f89a6a75b927b202c71aceaba0583c45b316`; 32 warmups, 512 measured iterations. Release mobile library was 530,496 bytes with the three project crates (no external Rust dependencies in this graph), and process peak RSS was 2,096 KiB. Times in microseconds:

| Workload | p50 | p95 | p99 | Max | Mesh updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chest review, withdraw, stale refusal, inverse deposit | 0.333 | 0.334 | 0.375 | 4.667 | 0 |
| Inspect portable backup and reject stale restore | 32.875 | 39.375 | 45.375 | 58.875 | 0 |
| Wallpaper, terrain-only | 4.667 | 5.000 | 7.292 | 12.083 | 512 |
| Outfit, actor-only | 3.167 | 3.417 | 7.375 | 26.959 | 512 |

GLES source `795de5ed46e9f150183ed2ff2db7d6dcd54dd2ac`, Mesa 26.3.0-devel (git-2ca4e495d9), OpenGL ES 3.2, Apple M1 Pro (G13S C0), 480 × 720 offscreen pbuffer, 240 measured frames after 32 warmups per scene. Peak RSS 70,944 KiB; pixel checks for island terrain, actor, movement, camera, and cottage all passed. Times in milliseconds:

| Scene | Vertices | Submit p50 / p95 / p99 | Finish p50 / p95 / p99 | Finish max |
| --- | ---: | ---: | ---: | ---: |
| Island | 15,720 | 0.001625 / 0.003583 / 0.013958 | 0.282 / 2.150 / 2.569 | 3.706 |
| Cottage | 1,116 | 0.001500 / 0.001667 / 0.003125 | 0.225 / 0.312 / 0.505 | 1.034 |

These are reproducible local development measurements, not physical phone or display performance, GPU utilization, or input-to-display latency. No screenshots were saved.

## v0.264: original cedar fence cache

Uninstrumented optimized Rust on Omarchy ARM64, three paired runs. 32 warmups then 512 scans or 256 reviews; median of run p50 and p99 in microseconds. Identical workload checksums; no hardware GPU or end-to-end frame claim. Run `bash scripts/bench-fence-lookup.sh`. Serialized record unchanged; derived cache adds 256 bytes per world.

| Workload | Before p50 µs | After p50 µs | Before p99 µs | After p99 µs | p50 gain |
|---|---:|---:|---:|---:|---:|
| kit_empty_1024_cells | 9.33 | 6.25 | 15.88 | 11.33 | 1.49× |
| four_fences_1024_cells | 11.67 | 6.29 | 17.83 | 11.29 | 1.85× |
| four_fences_review | 13.50 | 9.88 | 20.29 | 16.88 | 1.37× |
| eight_fences_1024_cells | 10.79 | 6.25 | 17.75 | 10.67 | 1.73× |

## v0.274: clone-free specimen donation review

Uninstrumented optimized Rust on Omarchy ARM64. Three paired runs; 32 warmups, 1,024 groups of 128 full six-specimen reviews. Median run p50 and p99 in ns per six-specimen review. Exact checksums and canonical before/after saves matched. No GPU or full-frame claim. Run `bash scripts/bench-donation-preview.sh`.

| Workload | Before p50 ns | After p50 ns | Before p99 ns | After p99 ns | p50 gain |
|---|---:|---:|---:|---:|---:|
| copperwake_counter | 1254 | 39 | 1466 | 41 | 32.15× |
| fossil_counter | 1251 | 37 | 1446 | 41 | 33.81× |
| outdoor_copperwake | 1276 | 37 | 1484 | 40 | 34.49× |

## v0.309: clone-free neighbor gift review

Uninstrumented optimized Rust on Omarchy ARM64. Three paired runs; 32 warmups, 1,024 groups of 128 full three-gift reviews. Median run p50 and p99 in ns per three-gift review. Exact checksums and canonical before/after saves matched. No GPU or full-frame claim. Run `bash scripts/bench-gift-preview.sh`.

| Workload | Before p50 ns | After p50 ns | Before p99 ns | After p99 ns | p50 gain |
|---|---:|---:|---:|---:|---:|
| mira_errand | 826 | 10 | 1028 | 11 | 82.60× |
| mira_completed | 829 | 10 | 1024 | 11 | 82.90× |
| not_near_resident | 850 | 5 | 1034 | 6 | 170.00× |

## v0.340: clone-free cottage shop review

Uninstrumented optimized Rust on Omarchy ARM64. Three paired runs; 32 warmups, 1,024 groups of 128 full eleven-item catalog reviews. Median run p50 and p99 in ns per eleven-item catalog review. Exact checksums, 33 independent purchase result/canonical-save digests, and read-only before/after saves matched. No GPU or full-frame claim. Run `bash scripts/bench-improvement-review.sh`.

| Workload | Before p50 ns | After p50 ns | Before p99 ns | After p99 ns | p50 gain |
|---|---:|---:|---:|---:|---:|
| cottage_counter | 3218 | 124 | 3458 | 166 | 25.95× |
| mail_counter | 3203 | 125 | 3446 | 152 | 25.62× |
| outdoor | 3164 | 82 | 3395 | 118 | 38.59× |
