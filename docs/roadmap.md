# Roadmap to v0.1024

The phases below are scope buckets, not a claim that every commercial feature will be matched. Each incremental version requires a distinct working deliverable and evidence. Expand the next slice according to observed playtest gaps; do not invent version-only commits.

| Range | Focus |
| --- | --- |
| 1–32 | Playable foundation, camera pitch and rolling terrain, controller/touch, collision, item collection, inventory, local versioned saves, pause and menus, original character models |
| 33–96 | Island terrain/biomes, water/coast, rivers and bridges, tools, trees and fruits, stones, flowers, crafting, fishing, bugs, fossils, daily reset |
| 97–192 | Daily real-world clock, seasons/weather, lighting, villagers with original personalities, conversations, relationships, visitors, quests, shops, museum, collection records |
| 193–320 | House and storage, loans/upgrades, interior/exterior decoration, furniture recipes, placement/rotation, wardrobe, player customization, room interaction, paths and terrain shaping |
| 321–448 | Progression, town layout, infrastructure, economy, milestones, travel and visiting, events, festivals, accessibility, input remapping, original content and polished camera |
| 449–576 | True 3D rendering, mesh/data sharing, LOD/culling/batching, performance, replay, visual consistency, desktop winit/wgpu, window/platform tests |
| 577–704 | Native Swift/Metal and Kotlin bridges/clients; app lifecycle, touch, offline saves, portability, accessibility, package testing |
| 705–832 | Optional local server, SQLite persistence, ConnectRPC, authentication/authorization, privacy-safe family/visitor invitations, deterministic multiplayer synchronization, robust conflicts |
| 833–960 | Content depth, island life and relationships, original seasonal events, animation, optional original audio, assist modes, performance and reliability polish |
| 961–1024 | End-to-end everyday playthroughs, data migration, performance comparisons, coverage and mutation improvements, security/auditing, docs, native candidate verification, deployment and release preparation |

Current development has pulled the shared native scene and mobile host bridges forward to reduce later platform duplication before expansion. Next: exercise the original Android GLES rendering path, fixed-tick native controls, and native app surfaces; continue expanding resource gathering, island life, progression, and original content. The scope buckets remain goals rather than a claim of parity.
