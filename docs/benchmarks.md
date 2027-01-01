# Benchmark policy

Use fixed seeds and input traces, fixed 60 Hz ticks, uninstrumented release builds, and separate full browser frame-time measurements. Record CPU, GPU, memory, p50/p95/p99 frame times, startup, artifact size, and dependency counts per client with exact architecture and source commit. Do not treat headless timing as hardware measurements. Compare on the same display and runtime; regression thresholds require a representative baseline.

v0.1.0 initial dependency-free Rust engine plus WASM bridge. Local WASM size and test evidence are in progress.md. Performance and physical-device measurements are not yet established.
