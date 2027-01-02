# Verified development progress

Target: v0.1024. First PR only after all genuine milestones. Main branch is the repository skeleton.

## v0.1.0 — playable foundation (1/1024)

- Deterministic Rust seed, fixed-point 60 Hz motion, walk/run, bounded opposing/analog input, diagonal speed, footprint collision, facing, and single-use shell gathering.
- WASM bridge and Astro browser playable prototype: original procedural island and explorer art, rolling depth projection/follow camera, keyboard/controller/touch affordances, visible shell count and interaction feedback.
- No proprietary assets or music; no native client, persistence, true 3D, or exact reference parity yet.
- Verification: 9 Rust tests, 3 Node tests, 2 browser tests per root and Pages path; both component line coverage 100%, world branch coverage 97.5%, WASM branch regions N/A (LLVM reports none). npm audit no vulnerabilities. Formatting, Clippy, and reproducible release WASM checked.
- Next: versioned local save/reload and offline support, camera/movement polish, item inventory, and broader gameplay loop. Omarchy only; Windows and Mac mini idle by design.
WASM size: 20130 bytes

## v0.2.0 — bounded local persistence (2/1024)

- Fixed 158-byte versioned original snapshot with seed, exact position, facing, tick, collected-shell bitmap, and integrity check. Validation rejects malformed, off-island, blocked, or inconsistent records atomically; no unsafe host pointers.
- Browser autosaves after movement and collection, offers manual Save island, and resumes on reload. Corrupt stored data is preserved until explicit replacement.
- 12 Rust, 4 Node, and 3 browser tests each root/Pages passed. Both Rust components meet 100% line and instrumented branch coverage.
- Next: offline reload/cache and camera calibration.

## v0.3.0 — offline installable web shell (3/1024)

- Content-addressed WASM, deterministic release asset digest, original SVG icon, PWA manifest, version-scoped service worker, and pre-cache of exact static app assets.
- Real Chromium offline reload resumes the same locally saved island; no external dependency calls. Both root and Pages-relative URLs verified.
- 12 Rust, 4 Node, and 4 browser tests per root/Pages passed; both Rust components maintain 100% line and branch coverage.
- Next: camera pitch/zoom and controls calibration, richer inventory, and input lifecycle.

## v0.4.0 — calibrated rolling-world camera (4/1024)

- Independent cylindrical ground projection, fixed pitch presets (island, vista, and overhead), frame-rate independent following, perspective depth scale, portrait-size framing, and horizon clipping to avoid folded far rows. Camera changes never modify player coordinates.
- C, camera button, or controller Y cycles the views. Original canvas art remains a prototype; this is not a measured exact scale or final true 3D match.
- Camera geometry and all three views tested, 12 Rust, 5 Node, and 5 browser tests per root/Pages; both Rust components maintain 100% line and branch coverage.

## v0.5.0 — safe pause and fresh input (5/1024)

- Escape and on-screen pause, focus/visibility-loss auto-pause, explicit resume, held-key release and no repeat resurrection, neutral-controller gating after connection/focus loss, and single-source directional precedence.
- Autosave flush only when dirty; paused simulation cannot advance or collect items.
- Actual browser focus-loss event and synthetic held-key regression; 12 Rust, 6 Node, and 6 browser tests each root/Pages. Rust components maintain 100% line and branch coverage.

## v0.6.0 — dedicated object pickup (6/1024)

- Separate world interaction and loose-object pickup, nearest eligible shell within 0.95 metres, deterministic tie order, no duplicate collection, and exact save update on pickup.
- F/button/Y collects; E/A interacts; camera on right-stick tilt or C. Touch provides distinct pickup and interaction. Controller input is synthetically tested, not hardware-verified.
- Real WASM-driven reachable shell fixture exercised in Chromium; 13 Rust, 6 Node, and 7 browser tests per root/Pages. Both Rust components 100% line and branch coverage.

## v0.7.0 — twenty-slot pockets (7/1024)

- Shared bounded pocket model: 20 slots, ten shells per stack, atomic capacity checks with no ground-item loss on full pockets. Compatible with prior 158-byte saves: validated shell bitmap reconstructs compact pocket stacks, with a tested 180-cell sand bound.
- Original pocket dialog (I, Pockets, or controller X), capacity/stack totals, accessible slot labels, and simulation pause while open. Input clears on close.
- 17 Rust tests, 6 Node tests, and 8 browser tests each root/Pages; 100% line and branch coverage on both Rust components.

## v0.8.0 — north-up island minimap (8/1024)

- Exact terrain/cottage map from shared WASM world cells, labelled acre sectors, live explorer marker, toggleable map independent of view rotation, and compact touch layout. No item locations leaked to map.
- Pre-rendered terrain, updates only when explorer position changes. 17 Rust tests, 7 Node tests, and 9 browser tests each root/Pages; both Rust components maintain 100% line and branch coverage.

## v0.9.0 — directional explorer art and gait (9/1024)

- Original front, profile, and rear explorer art from the authoritative Rust facing direction; hair, eyes, satchel, and limbs visibly respond to movement. Walking/running animation only advances on actual motion, preserving stride across high-refresh frames and stopping at obstacles or release. Both facing axes survive saves.
- 18 Rust tests, 8 Node tests, and 10 browser tests each root/Pages; Rust line and branch coverage remains 100% in both components.

## v0.10.0 — redraw only when visual state changes (10/1024)

- Allocation-free frame gate compares position, camera, facing, view, gait, collected items, and viewport revision. Fixed-step simulation and controller polling continue, but redundant full canvas draws are skipped while still or paused.
- Instrumented Chromium test observes zero full world paints during 500 ms idle and 300 ms paused windows, and verifies redraw after movement, camera change, and resizing. These are paint-count checks, not physical GPU/CPU measurements.
- 18 Rust, 9 Node, and 11 browser tests each root/Pages; both Rust components maintain 100% line and branch coverage.
- Next: richer terrain and natural ground art, more gathering and actual tools, inventory item kinds and save evolution, followed by real daily life and social systems.

## v0.11.0 — mixed item pockets and fallen twigs (11/1024)

- Four original starter twigs on the meadow, dedicated interaction hint, loose pickup, distinct pocket stack kind and display, correct save/redraw after collecting either item.
- DW02 migration retains the prior fixed snapshot length and all original coordinates, shells, and facing. Actual v0.10 WASM-generated fixture loads into DW02; invalid legacy twig bits are rejected.
- 21 Rust tests, 10 Node, and 12 browser tests each root/Pages; both Rust components 100% line and branch coverage.

## v0.12.0 — first workbench recipe (12/1024)

- Five starter branches, accessible cottage frontage, original twig rod recipe requiring five collected branches at the cottage workbench. Material consumption is atomic, duplicate crafting prevented, tool occupies a pocket slot.
- DW03 adds one validated tool byte (159 bytes); DW01 and DW02 migrate, including checking their original collectible positions. A restored rod must have five gathered branches to pay its cost.
- 26 Rust tests, 10 Node, and 13 browser tests per root/Pages; both Rust components 100% line and branch coverage. Browser fixture walks real Rust paths to collect five twigs and craft, then verifies tool persistence.
- Next: fishing rod selection, casting, and catch/release mechanics.

## v0.13.0 — functional fishing cast and release (13/1024)

- Select/stow crafted rod with R/button. E/A casts from a sandy shore toward sea, seeded fixed-step bite delay, visible bobber and bite indicator, early/timed/late reel, and movement cancellation. Pause freezes the fishing countdown. Current practice catches release the fish; equipment and active cast are session-only.
- Real browser fixture crafts the rod and walks to a reachable beach with Rust movement before casting, observing the bite, and reeling.
- 29 Rust, 10 Node, and 14 browser tests each root/Pages; both Rust components 100% line and branch coverage.

## v0.14.0 — retained coastal fish (14/1024)

- Successful timed reels retain an original coastal silverfin in one separate pocket slot per fish; full pockets safely release the catch. Materials still stack separately. Count and pocket display update immediately.
- DW04 (161 bytes) records verified fish count with rod requirement and total slot capacity; all three earlier snapshot versions load, corrupt/fuller-than-capacity records reject atomically. Cast remains session-only.
- 32 Rust, 10 Node, and 14 browser tests each root/Pages. Both Rust components hold 100% line/branch coverage. Browser verifies a retained fish and rod after reload.
- Next: collection/creature variety, earned island currency, and richer environmental art and terrain.

## v0.15.0 — original natural terrain artwork (15/1024)

- Reduced checkerboard contrast, original sparse grass blades and beach texture, and layered foam along real shoreline edges. Ground art is deterministic, while shared movement/collision remains unchanged. Read-only terrain cache uses one KiB and eliminates repeated ground/shore WASM reads.
- Original browser screenshot reviewed; 32 Rust, 11 Node, and 14 browser tests each root/Pages passed. Both Rust components maintain 100% line and branch coverage.
- Next: actual calendar/time and environmental variation, creature journal, and island economy. Keep improving original art and camera while adding playable systems.

## v0.16.0 — real local island calendar (16/1024)

- Rust validates platform-fed civil year/month/day/hour/minute, leap days, seasons, and four day phases. Wall-time is separate from the deterministic simulation tick and no network/time-zone permission is needed. Browser displays local date/time and updates on minute changes, including midnight.
- 34 Rust, 12 Node, and 15 browser tests each root/Pages; both Rust components maintain 100% line/branch coverage. Browser clock advances across midnight in a real rendered app.

## v0.17.0 — four real-time lighting moods (17/1024)

- Original sky/sea gradients and ambient colors for dawn, day, dusk, and night; cottage window glows after dark. Changes affect world art without darkening HUD. Render gate includes lighting phase, so minutes within the same phase do not trigger redundant paints.
- Browser clock moves from day to dusk while stationary; canvas changes but saved position is unchanged. 34 Rust, 13 Node, and 16 browser checks per root/Pages; Rust coverage 100% line and branch.

## v0.18.0 — original seasonal landscape changes (18/1024)

- Northern hemisphere winter, spring, summer, and autumn palettes for meadow, foliage, trunks, and blossom/leaf accents. Sand and authoritative terrain remain stable. One season/lighting lookup per frame rather than per tile; render gate invalidates only when phase or season changes.
- Real browser calendar boundary switches sky-independent terrain from winter to spring without changing inventory. 34 Rust, 14 Node, and 17 browser checks per root/Pages; both Rust components 100% line/branch coverage.

## v0.19.0 — seeded seasonal island weather (19/1024)

- Original deterministic three-hour weather schedule by island seed and local civil date; clear, cloudy, rainy, and winter snowfall conditions. Weather is simulated rather than fetched. A distinct weather label, atmospheric colors, and sparse precipitation marks are independent of HUD and use the existing dirty-frame gate.
- Weather remains identical within an interval and after reload; browser advances across intervals. 35 Rust, 15 Node, and 18 browser checks per root/Pages; both Rust components 100% line and branch coverage.

## v0.20.0 — first permanent wildlife journal (20/1024)

- Nature journal (J or button) reveals the original silverfin entry and fish illustration on discovery; lifetime successful reels count even if pockets are too full to retain the fish. Modal pauses movement, hidden art remains hidden until discovery.
- DW05 persists lifetime catch count independent of current pockets; prior DW04 counts migrate conservatively from retained fish, and invalid history is rejected atomically.
- 36 Rust, 15 Node, and 19 browser checks per root/Pages. Both Rust components maintain 100% line and branch coverage, and the actual fishing-to-reload route verifies the unlocked journal.

## v0.21.0 — first fictional island currency and drop-off sale (21/1024)

- Face the cottage counter to sell shells for 40 or coastal silverfin for 120 original island coins. Each sale removes one item, credits an integer ledger, rejects empty/remote/overflowed sales, and preserves wildlife history. No real-world currency or payment.
- DW06 persists sold counts and validates sales against gathered shells and lifetime catch totals, reconstructing remaining pockets with exact balance; prior versions still load.
- 40 Rust, 15 Node, and 20 browser checks per root/Pages. Both Rust components 100% line and branch coverage. Actual browser path catches, gathers, sells, reloads, and verifies the journal is unchanged.

## v0.22.0 — compact exploration HUD (22/1024)

- Original collapsible notes and action panel; mobile starts compact with interaction feedback still visible. H/Show notes reveals saves, inventory, journal, map, and pause; cottage interaction expands the relevant commands. Focus is restored safely if actions become hidden.
- 40 Rust, 15 Node, and 21 browser checks per root/Pages. Tests include touch interaction, compact/expanded states, and saved feedback. Both Rust components maintain 100% line and branch coverage.
- Next: broaden fish/species and daily systems, portable backup import/export, cottage improvements, and richer original town/community.

## v0.23.0 — daily shore refresh at 05:00 (23/1024)

- Validated local gameplay-day key with 05:00 boundary (including leap dates/year rollover), monotonic day watermark, and shell availability reset once when a later day arrives. Starter twigs remain permanent. Shell lifetime count and sales are separate from the daily harvested bitmap; daily refresh cannot erase inventory, income, or journal. Clock reversal does not refresh.
- DW07 adds persisted day and lifetime counter plus expanded shell sale count, retaining DW01–DW06 compatibility. A migrated save adopts its initial observed day without respawning or changing prior evidence. Real DW06 fixture is generated from exact v0.22 code and retains one sold shell, one unsold shell, 40 coins, and original fish discovery.
- 45 Rust, 16 Node, and 22 browser checks per root/Pages; both Rust components 100% line and branch coverage. Offline browser test crosses 05:00, reloads, picks up the refreshed shell, reloads again, and verifies no duplicate refresh.

## v0.24.0 — portable offline island backup and restore (24/1024)

- Backup dialog exports a compact text snapshot and accepts bounded local files without transmitting them. Rust validates checksum/version/invariants without modifying the live world; actual replacement requires explicit confirmation. Damaged files never replace current data. On success the camera, map, terrain, equipment state, and persisted inventory are refreshed.
- Corrected a close-event race so a fresh movement press after closing the backup dialog works. 45 Rust, 17 Node, and 23 browser checks per root/Pages; 100% line and branch coverage in both Rust components. Browser verifies a downloaded file, corrupt import rejection, unchanged current save before confirmation, and restored coordinates after confirmation.

## v0.25.0 — first original island resident (25/1024)

- Alder Finch, an independently designed cream-and-teal bird with a saffron scarf, stands at a reachable meadow location and appears on the island map. Original conversations respond to local weather and day phase. Talking requires facing the resident; the conversation dialog stops movement and controller actions while open.
- 47 Rust, 17 Node, and 24 browser checks per root/Pages; both Rust components preserve 100% line and branch coverage. The resident is a nonblocking standing prototype; pathfinding and relationship progression are next.

## v0.26.0 — daily resident friendship progression (26/1024)

- First daily greeting to Alder earns one bounded friendship point; repeated conversations earn none, and the following 05:00 gameplay day unlocks another point. The monotonic day watermark prevents duplicate points after a clock rollback. Dialog displays the relationship and greeting result.
- DW08 persists relationship score and greeting date, validates their consistency, and migrates old saves. Browser verifies greeting, reload, next-day award, and attempted backward-clock repeat.
- 49 Rust, 17 Node, and 25 browser checks per root/Pages; both Rust components maintain 100% line and branch coverage.

## v0.27.0 — daily resident gift transaction (27/1024)

- An explicit shell gift during conversation adds up to two friendship points once per gameplay day; repeats, missing items, remote interaction, and maximum friendship do not consume items. The independent lifetime shell ledger records gifts separately from sales, keeping coins unchanged. Original resident response acknowledges the choice.
- DW09 records validated gift count/day, prevents gift and sale totals exceeding gathered shells, and restores remaining pockets. Legacy snapshots migrate without inventing gifts.
- 51 Rust, 17 Node, and 26 browser checks per root/Pages; both Rust components 100% line and branch coverage. Browser obtains a real shell, gives it to Alder, rejects a repeated gift, and reloads with the exact new relationship and unchanged coin balance.
- Next: build a second original creature, broaden resident activity and interior interactions, and improve the environment and true 3D presentation.

## v0.28.0 — evening moonstripe discovery (28/1024)

- An original violet-and-gold fish visits the coast at dusk and night; the cast fixes its species even if the clock changes before the bite. Silverfin remain available in daylight and dawn. Each species occupies individual pocket slots, has its own lifetime journal and original illustration, and sells for a distinct value (120 or 180 coins).
- DW10 adds the moonstripe inventory and catch/sale ledger. Old DW01–DW09 snapshots retain their original catches and coins; impossible provenance and over-capacity saves remain rejected.
- 54 Rust, 17 Node, and 28 browser checks per root/Pages; 100% Rust line and branch coverage (world 1,622/1,622 and 358/358; WASM 508/508 and 28/28). Browser catches a night fish, reloads, and independently checks sale value and retained discovery.

## v0.29.0 — walkable starter cottage (29/1024)

- Facing the cottage exposes its workbench, counter, and entry; interact again or select Enter cottage. A separate 6×5 indoor scene uses the same fixed-step movement, keyboard/controller/touch inputs, and shared Rust furniture/wall collision. The marked south doorway is the only normal exit; outside position and facing stay unchanged.
- Original cutaway wood floor, paint, window, woven rug, bed, shelves, and the existing explorer create an indoor location. Exterior map and camera controls are suspended indoors; pockets and journal remain available. This first indoor milestone restores outside after a reload.
- 56 Rust, 17 Node, and 29 browser checks per root/Pages; 100% line and branch coverage (world 1,730/1,730 and 386/386; WASM 570/570 and 28/28). Browser enters, walks, rejects remote exit, leaves at door, and confirms identical outside coordinates and inventory.

## v0.30.0 — exact indoor resume and offline save (30/1024)

- DW11 persists the indoor scene, precise local coordinates, and facing while independently preserving exterior coordinates and facing. Older DW01–DW10 snapshots restore outside. Invalid room flags, occupied furniture, out-of-bounds positions, invalid facing, and remote exterior anchors are rejected before changing the current island.
- Entering and leaving persist immediately; indoor movement and facing participate in the automatic save gate. A reload restores the room, player, and scene controls without exposing outdoor interactions.
- 57 Rust, 17 Node, and 30 browser checks per root/Pages; 100% Rust line and branch coverage (world 1,810/1,810 and 412/412; WASM 572/572 and 30/30). Offline reload verifies exact room position and facing bytes and rejects leaving from away from the doorway.

## v0.31.0 — rearrange the cottage (31/1024)

- Two curated arrangements move the bed and shelves between wall-side and window-framing positions. Original room rendering reads the shared furniture coordinates, and the same Rust collision grid updates atomically. Moving furniture onto the explorer is rejected without changing the arrangement.
- DW12 saves the selected arrangement even when outside; previous DW11 indoor saves retain their location and migrate to the original layout. Invalid layout IDs and impossible indoor positions are rejected.
- This begins home customization with two complete arrangements; arbitrary item placement and purchaseable furniture are future work.
- 59 Rust, 17 Node, and 31 browser checks per root/Pages; both Rust components 100% line and branch coverage (world 1,887/1,887 and 430/430; WASM 587/587 and 32/32). Browser verifies a changed room image, reload, exit, and re-entry. A pre-existing greeting test now waits for the island-ready signal after reload rather than sending a key before startup.

## v0.32.0 — interact with cottage furniture (32/1024)

- Face the bed to rest; interact again or move to stand. The explorer appears in bed while resting, but its collision-safe floor location remains the return point. Furniture cannot be rearranged while resting, and loading a save returns the explorer safely to the floor. Face the shelves to read a short original island observation.
- New Rust interaction and movement tests verify the actual furniture target, no remote actions, and safe standing. 61 Rust, 17 Node, and 32 browser checks per root/Pages passed, with 100% Rust line and branch coverage (world 1,946/1,946 and 436/436; WASM 617/617 and 32/32).

## v0.33.0 — starter dawnbell garden (33/1024)

- Four original garden beds in the clearing support planting starter seeds, watering, and blooming. Unwatered seedlings remain unchanged; watered plants bloom after the next forward 05:00 island-day boundary. Backward clocks cannot duplicate growth. The original pink dawnbell, soil, wet soil, seedlings, and map markers are rendered from shared Rust state.
- DW13 persists each plot independently and rejects malformed states and uninitialized-day plant histories. Older snapshots migrate with empty beds.
- 64 Rust, 17 Node, and 33 browser checks per root/Pages; both Rust components 100% line and branch coverage (world 2,061/2,061 and 462/462; WASM 649/649 and 34/34). Browser plants, waters, rejects repeated watering, advances through 05:00, and reloads a blooming plot.

## v0.34.0 — harvest and sell dawnbells (34/1024)

- Pick a blooming dawnbell using the normal pickup action, then replant its empty bed. Dawn­bells stack in pockets; full pockets or a saturated ledger leave the flower untouched. Sell at the cottage counter for 60 coins. A separate lifetime harvest/sale ledger prevents duplicate sale or inventory creation.
- DW14 persists the new accounting and preserves all previous plot states, fish, shell, gift, and cottage data. The inventory insertion path now uses a single bounded atomic proposal for all item types.
- 68 Rust, 17 Node, and 35 browser checks per root/Pages passed. Both Rust components retain 100% line and branch coverage (world 2,203/2,203 and 484/484; WASM 671/671 and 36/36). Browser tests prove pickup, duplicate rejection, reload, sale, and retained coins.

## v0.35.0 — daily tree shaking and renewable branches (35/1024)

- Face and shake an ordinary tree to release one visible branch onto the ground. Pick it up separately; a full pocket/ledger leaves the branch available. The same tree remembers its remaining drop or completed collection until the next forward 05:00 day. Renewably gathered branches participate in existing twig-rod crafting without changing prior starter twig provenance.
- DW15 stores two compact bits per island tile plus the lifetime tree-branch ledger. Non-tree drops, invalid states, dayless histories, and impossible or overflowing retained quantities are rejected; older saves have never-shaken trees.
- 71 Rust, 17 Node, and 36 browser checks per root/Pages; 100% Rust line and branch coverage (world 2,368/2,368 and 528/528; WASM 702/702 and 38/38). Browser shakes, reloads the visible drop, picks up, rejects repeated shaking, advances the day, and gathers another branch.

## v0.36.0 — natural rain waters garden beds (36/1024)

- Rain observed by the local island clock waters all unwatered seedlings on the current gameplay day, including when the player is indoors. Dry, snowy, old-day, or repeated observations cannot water a second time. Watered plants still require the next forward 05:00 boundary to bloom. No unobserved rainfall is invented across closed-app intervals.
- Uses the existing deterministic weather and persistent plot states without another format change. The browser updates the water sheen and saves rainfall-driven moisture immediately.
- 73 Rust, 17 Node, and 37 browser checks per root/Pages; 100% Rust line and branch coverage (world 2,403/2,403 and 536/536; WASM 723/723 and 38/38). Browser plants during a rainy interval, observes natural watering, reloads, and verifies the next-day bloom.

## v0.37.0 — atomic crafting capacity and recipe preview (37/1024)

- The workbench now previews missing materials, available capacity, and existing ownership. Crafting a rod requires a valid final pocket arrangement: spending five twigs may leave a partly filled twig stack, so the new tool cannot exceed the 20 slots. A rejected recipe does not consume any materials.
- 76 Rust, 17 Node, and 38 browser checks per root/Pages passed with both Rust components at 100% line and branch coverage (world 2,459/2,459 and 544/544; WASM 755/755 and 38/38). A validated full-pocket browser fixture rejects crafting with six twigs and 190 shells, then accepts after ten shells are sold, retains one twig, and restores the rod after reload.

## v0.38.0 — craftable watering can and area watering (38/1024)

- The second tool uses three twigs, occupies one pocket slot, and is owned persistently. Its workbench preview is atomic, and equipping it stows the rod and cancels any cast. Press T or tap Equip watering can, then use interact on a garden bed to water it and its orthogonally adjacent seedlings; an already-watered or empty bed cannot produce extra progress.
- DW16 adds one validated ownership flag and deducts its recipe cost on restore; earlier snapshots have no can. Original held-tool art, separate recipe, and scrollable notes keep the full workbench accessible on smaller screens.
- 81 Rust, 17 Node, and 40 browser checks per root/Pages passed, both Rust components 100% line and branch coverage. Browser proves actual crafting, two-bed watering, preserved ownership, and repeat rejection.

## v0.39.0 — live contextual interaction hints (39/1024)

- Shared read-only Rust hints follow the actual faced tile, tool, catch, garden, and cottage state. A compact HUD tells players which action is applicable, from shaking trees and harvesting flowers to rest, leave, cast, reel, and water. Stale recipe and sale options are dismissed when the player walks away or equips a tool, without mutating the simulation.
- 82 Rust, 17 Node, and 42 browser checks per root/Pages passed; 100% Rust line and branch coverage (world 2,782/2,782 and 598/598; WASM 802/802 and 40/40). Browser verifies leaving the workbench hides unavailable controls and garden prompts progress from plant to water to wait.

## v0.40.0 — cycle tools with keyboard, touch, or controller (40/1024)

- Empty hands, rod, and watering can form a shared deterministic cycling ring that skips unavailable items. Q and the visible Next tool button cycle forward; standard gamepad d-pad left/right cycle backward/forward. Switching cancels a cast, holding a control does not retrigger, and focus loss requires a fresh neutral controller observation.
- 84 Rust, 18 Node, and 43 browser checks per root/Pages passed; 100% Rust line and branch coverage (world 2,834/2,834 and 608/608; WASM 827/827 and 40/40). A synthetic standard-gamepad browser fixture verifies fresh presses, held controls, focus loss, and neutral rearming; no physical controller was claimed.

## v0.41.0 — return caught fish to the ocean (41/1024)

- The pockets dialog offers species-specific release actions. A retained silverfin or moonstripe can be released individually from a beach facing open sea. Inland/indoor, invalid-species, and empty-pocket attempts are rejected. Release earns no coins; lifetime discoveries stay in the nature journal. The release uses the same shared shore target as casting, and existing save provenance already represents catches not retained or sold.
- 86 Rust, 18 Node, and 45 browser checks per root/Pages passed; 100% Rust line and branch coverage (world 2,886/2,886 and 624/624; WASM 835/835 and 40/40). Browser releases a genuine caught fish, verifies journal and zero balance after reload, and rejects an inland release without losing inventory.

## v0.42.0 — original sunpear trees and three-day regrowth (42/1024)

- A deterministic subset of ordinary island trees grows visible sunpears. Shaking a ripe tree drops a fruit, pickup stores it in a bounded stack, and the tree regrows after three forward island days. An uncollected drop survives day changes independently of regrowth. Growing trees still supply renewable branches.
- Gregorian ordinal arithmetic handles month, year, leap-year, and multi-day offline transitions without iterating over days; backwards dates cannot regenerate fruit. DW17 packs a four-bit state per tile and a harvest ledger while preserving older saves. Corrupt non-fruit states and impossible inventories are rejected.
- 92 Rust, 18 Node, and 46 browser checks per root/Pages passed with 100% Rust line and branch coverage (world 3,108/3,108 and 680/680; WASM 868/868 and 44/44). Browser shakes, reloads, collects, crosses a month boundary, and verifies three-day regrowth and two retained sunpears.

## v0.43.0 — sunpear sales and gifts (43/1024)

- A sunpear sells for 100 coins at the cottage counter or can be given to Alder for up to three friendship points. Fruit and shell gifts share one daily limit; a fruit gift never earns coins. Separate sale and gift ledgers account for every harvested fruit and prevent duplication.
- DW18 migrates the earlier fruit inventory and validates joint sale/gift provenance and the shared gift-day history.
- 96 Rust, 18 Node, and 48 browser checks per root/Pages passed with 100% Rust line and branch coverage (world 3,222/3,222 and 706/706; WASM 883/883 and 46/46). Browser verifies both the sale and the relationship gift, rejects repeats, and reloads the outcomes.

## v0.44.0 — experimental depth-tested island view (44/1024)

- The optional 3D preview uses raw WebGL2 and original low-poly geometry for the rolling terrain, water, trees, fruit, loose items, cottage, garden, resident, and explorer. It follows the same Rust game state and camera settings; original 2D presentation remains available and is used indoors. No external renderer dependency or proprietary assets.
- Static mesh buffers are cached across ordinary movement, with one island and one explorer draw call. Unsupported or lost WebGL contexts restore the original view rather than stopping gameplay. This is an early 3D foundation, not completed visual parity or a native GPU implementation.
- 96 Rust, 19 Node, and 50 browser checks per root/Pages passed, 100% Rust line and branch coverage. The real headless WebGL2 browser verifies movement changes the visible 3D scene without uploading static geometry, and unavailable-WebGL fallback.

## v0.45.0 — 3D held tools, stride, and fishing line

- The experimental 3D view now renders a held rod or watering can, animates the avatar stride in the vertex shader, and shows the actual cast target, line, and bobber. The bite changes bobber geometry, and reeling removes it. Terrain is kept in its cached buffer during walking, equipment changes, and casting/reeling; changed ecological/items state invalidates the scene. Separate actor and fishing buffers are uploaded only on relevant state changes.
- 96 Rust, 20 Node, and 51 browser checks per root/Pages passed. Both Rust components remain at 100% line and branch coverage. The WebGL2 fishing browser test reads rendered pixels, verifies the third draw pass during a real cast and its removal on catch, and confirms the static island upload count is unchanged.
- Visual QA reviewed a headless screenshot of the actual original low-poly scene. It is an early preview; richer landscape lighting, shadows, foliage, character models, animation, and native GPU rendering remain future work.

## v0.46.0 — rounded 3D foliage and original character shapes

- Original ring-based low-poly ellipsoids replace angular tree crowns and heads, with directional face shading. Tree and resident ground-contact shadows, subtle grass clusters, and readable resident eyes add depth without textures, dependencies, or new draw calls.
- The geometry test checks deterministic finite meshes, visible shadow geometry, and bounds across all four seasons. 96 Rust, 21 Node, and 51 browser checks per web path passed; 100% Rust line and branch coverage remains intact.

## v0.47.0 — 3D shoreline foam, weather, and atmospheric perspective

- Original procedural foam strips follow the real coastline. A bounded shader adds world-locked ocean ripples, distance haze, weather-dependent ambient lighting, and sparse rain/snow marks with no extra draw calls or texture assets. Idle weather remains stationary, and weather changes reuse the existing mesh.
- 96 Rust, 22 Node, and 52 browser checks per path passed, including rendered day-to-night variation without terrain buffer uploads. Both Rust coverage gates remain 100%.

## v0.48.0 — actionable fishing guidance and efficient resident prompts

- The shared engine exposes the same shore target check to contextual hints as actual fishing. Inland or inward-facing players see an instruction to face open water rather than a misleading cast prompt; waiting and bite prompts retain precedence. Ordinary conversation no longer invalidates static 3D geometry.
- 96 Rust, 22 Node, and 53 browser checks per path passed, including a real shore-facing reversal and rejected cast. The world has 3,230/3,230 lines and 708/708 instrumented branches covered; WASM remains at 100%.

## v0.49.0 — gift a home-grown dawnbell

- Give Alder a dawnbell for four friendship points, sharing the daily gift slot with shells and sunpears. Gifting does not credit the sales balance. DW19 extends the fixed snapshot by four bytes and validates joint flower sales/gifts against actual harvests; prior fruit gifts and their daily lock are preserved.
- 98 Rust, 23 Node, and 54 browser checks per web path passed. The real DW18 fruit-gift snapshot migrates and cannot grant another daily gift. The browser verifies bloom harvesting, gifting, reload, no coins, and rejection of another gift. World lines 3,302/3,302, branches 724/724; WASM 890/890 and 48/48.

## v0.50.0 — persistent island field guide

- The nature journal includes three original illustrated island discoveries: coastal fan shell, dawnbell, and sunpear. Unknown finds reveal only discovery hints, while lifetime collection totals and current pocket counts remain distinct after sales and gifts. No additional save fields are required.
- 98 Rust, 23 Node, and 55 browser checks per root/Pages passed. The browser verifies discovery, hidden undiscovered art, gifting, and revisiting the guide after reload. Rust world line/branch coverage 3,308/3,308 and 724/724; WASM 901/901 and 48/48. README and next-step roadmap reflect actual gameplay.

## v0.51.0 — recoverable WebGL context loss

- A real GPU-context loss switches to the original playable canvas, preserves island state and camera selection, disables retry while the browser restores its context, and recreates shaders and buffers only on explicit retry. No world reset or save interruption.
- 98 Rust, 23 Node, and 56 browser checks per path passed. The Chromium `WEBGL_lose_context` test exercises actual loss, 2D movement, local saving, restoration, and fresh 3D buffers. This verifies simulated browser loss/recovery, not a physical GPU failure. Both Rust coverage gates remain at 100%.

## v0.52.0 — craft a shovel and dig/fill grass holes

- Craft a twig shovel for four twigs at the cottage workbench. It occupies one pocket slot, supports button/G/tool-cycle equip and mutual exclusion with existing tools, and has distinct original 2D/3D geometry. Dig or fill the actual facing tile; reject water, solid features, cottage access, and the player's own footprint. Holes obstruct movement and persist across reload until filled or the next forward island day.
- DW20 adds the shovel flag and a compact 1,024-bit hole map; validation rejects invalid tool costs, holes under the player, and holes without a legitimate shovel/day. A genuine DW19 flower-gift save migrates. Both Rust components retain 100% line/branch coverage; 24 Node and 58 browser checks per path passed, including craft, equip, dig, reload, fill, and next-day reset.

## v0.53.0 — renewable buried fossils and cottage trade

- Deterministic grass marks select buried fossils from seed and island day. Excavation adds a single fossil pocket slot and leaves a hole; filling or reopening the hole cannot duplicate the find. Full pockets leave the buried find untouched. A fossil sells for 250 coins.
- DW21 adds the daily excavation bitmap and separate lifetime/sales ledgers. Real DW20 shovel/holes migrate without losing edits; malformed markers and impossible fossil provenance are rejected.
- 108 Rust, 25 Node, and 60 browser checks per root/Pages passed. World coverage 3,846/3,846 lines and 852/852 branches; WASM 983/983 and 52/52. Browser verifies digging, filling, reload, no duplicate excavation, sale, and retained balance.

## v0.54.0 — permanent fossil collection and donation

- Donate a first spiral imprint fossil at the cottage counter to the island's permanent collection. Donation consumes the specimen, yields no currency, and cannot be repeated for an already exhibited kind; duplicates can still be sold. The fourth original illustrated field guide entry shows lifetime discoveries, pockets, and exhibition status.
- DW22 adds a one-byte donation flag with strict joint sales/donation provenance. Real DW21 unspent-fossil snapshots migrate and donate once. 110 Rust, 26 Node, and 61 browser checks per path passed; world 3,930/3,930 lines and 868/868 branches; WASM 995/995 and 54/54.

## v0.55.0 — fill holes without a shovel

- Empty hands can kick soil into the facing hole with the normal interact control. No remote filling or indoor mutations; the same shared footprint and ground checks apply. Stowing the shovel exposes the correct contextual action instead of an empty interaction.
- 111 Rust, 26 Node, and 62 browser checks per path passed. Actual movement hits a hole boundary, then crosses the filled tile. Browser verifies shovel dig, stow, kick, and reload. Both Rust components retain 100% line/branch coverage (world 3,977/3,977 and 876/876; WASM 1,003/1,003 and 54/54).

## v0.56.0 — original cedarwing beetles and a craftable net

- Deterministic daily cedarwing perches on island trees remain visible in both original renderers. Craft a five-twig net, equip by N, button, or tool cycle, and catch the facing beetle. Captured perches stay empty until a forward island day; full pockets leave the beetle untouched. Captures occupy single slots and sell for 140 coins.
- DW23 adds net ownership, daily capture bitmap, and lifetime/sales ledgers. Real DW22 fossil-donation saves migrate; impossible net costs and insect provenance are rejected. Both Rust coverage gates remain 100% (world 4,341/4,341, 956/956; WASM 1,068/1,068, 56/56). 27 Node and 65 browser checks per root/Pages passed.

## v0.57.0 — donated and released wildlife, persistent discoveries

- Donate one cedarwing to the island collection or voluntarily release it on outdoor grass from pockets. Both actions consume the retained specimen without coins, preserve lifetime discoveries, and cannot duplicate or sell disposed insects. The original illustrated beetle card shows discovery, pocket count, and exhibit status.
- DW24 adds the donation flag and release count, with joint sales/donation/release provenance validation; genuine DW23 captured-beetle snapshots migrate. Both Rust coverage gates remain 100% (world 4,472/4,472 lines and 980/980 branches; WASM 1,085/1,085 and 58/58). 28 Node and 67 browser checks per URL layout passed.

## v0.58.0 — running frightens wildlife

- Running within 1.35 m of a perched cedarwing scares it away until the next forward island day, while walking does not. The simulation checks only a bounded neighborhood after actual running movement. The renderer removes the beetle, reports the scare, and saves the new state; flight never counts as a capture.
- DW25 packs fled perches separately from captured perches and rejects impossible or overlapping outcomes. Genuine DW24 exhibit saves migrate. 122 Rust, 29 Node, and 68 browser checks per URL layout passed. World coverage 4,580/4,580 lines, 1,008/1,008 branches; WASM 1,092/1,092 and 60/60.

## v0.59.0 — hold the net to creep, release to swing

- Holding keyboard Interact, the standard controller action button, or a pointer action braces the net. The Rust fixed-step engine slows movement to 25 mm/tick and does not frighten wildlife while braced, even if run is held. Release swings once; focus loss, modal opening, pause, or switching tools cancels the transient aim without catching. The aim is intentionally not saved. The 3D held-tool pose changes without uploading island terrain.
- 123 Rust, 29 Node, and 69 browser checks per path passed. Rust coverage 4,650/4,650 lines and 1,020/1,020 branches; WASM 1,112/1,112 and 60/60. Browser verifies hold, pause, fresh resume/release, and actual capture.

## v0.60.0 — readable net strike and resilient controller release

- Original 2D and 3D net poses distinguish carrying, bracing, and a brief 170 ms strike. The three-state actor mesh is updated only when the pose changes; reduced-motion users skip the strike animation. Pointer release is scoped to the matching pointer, and a disconnected controller cancels aim without catching; a fresh neutral state and press/release are necessary to swing again.
- 123 Rust, 29 Node, and 71 browser checks per path passed, including controller disconnect/reconnect and the three distinct 3D actor-state uploads, with no further uploads once idle. Both Rust components retain 100% line and branch coverage.

## v0.61.0 — distinct seasonal amber lantern moths

- A second original insect inhabits separate trees April–October. Amber lantern moths have their own catch, one-slot inventory type, hand-drawn journal illustration, distinct 2D/3D wings, and 210-coin sales price. Cedarwing perches and the original daily capture/flee rules remain stable.
- DW26 adds separate lifetime and sales ledgers and validates captures against their actual species. Genuine DW25 cedarwing saves migrate without inventing moth captures. 127 Rust, 30 Node, and 73 browser checks per root/Pages passed; world coverage 4,818/4,818 lines and 1,044/1,044 branches; WASM 1,134/1,134 and 62/62.

## v0.62.0 — amber moth stewardship and independent exhibits

- Donate one amber moth to the permanent island collection or release it from pockets on grass. The moth has its own persistent exhibit status, sale/release/donation provenance, and pocket actions, independent of cedarwing discoveries. Neither donation nor release generates currency.
- DW27 migrates a genuine DW26 retained-moth save and conserves all moth counts. 130 Rust, 31 Node, and 75 browser checks per web path passed; world coverage 4,946/4,946 lines and 1,068/1,068 branches; WASM 1,151/1,151 and 64/64.

## v0.63.0 — permanent aquarium specimens

- Donate the first coastal silverfin and moonstripe to independent permanent island exhibits; both consume one legitimate retained fish without coins. Sales and releases remain separate, and a donated specimen cannot be sold again. Both journal fish cards show exhibit status independently.
- DW28 adds a two-bit fish donation mask and checks donation, sale, retained fish, and lifetime catches together. Genuine DW27 moth-exhibit saves migrate. 132 Rust, 32 Node, 77 browser checks per root/Pages passed; world coverage 5,053/5,053 and 1,088/1,088; WASM 1,163/1,163 and 66/66.

## v0.64.0 — original collection cabinet and exhibit tally

- The cottage collection cabinet now shows five independent donation spaces with original artwork for actual exhibits and empty spaces for undonated specimens. Open it at the drop-off counter or from the indoor shelf after an exhibit is donated. The shelf itself displays miniature specimen plaques and the cabinet pauses player movement; it does not depend on pocket contents.
- 133 Rust, 32 Node, and 79 browser checks per path passed, including empty cabinet, actual shelf access, donated-only art, and reload. Rust coverage 5,086/5,086 lines and 1,092/1,092 branches; WASM 1,168/1,168 and 66/66. No storage schema change.

## v0.65.0 — reviewed bulk sales

- Select any combination of eight sellable find kinds, review the exact coin quote, and explicitly confirm a single atomic transaction. Unselected finds, tools, and twigs are retained; invalid provenance aborts the entire sale. The sale tray pauses movement, validates the actual counter, and closes after a successful sale.
- 134 Rust, 32 Node, and 80 browser checks per path passed. World coverage 5,175/5,175 and 1,106/1,106; WASM 1,178/1,178 and 66/66. Browser reviews two separate chosen kinds and confirms their saved 160-coin total without losing the rod.

## v0.66.0 — plant and grow new sunpear trees

- Plant a retained sunpear into the facing grass hole through pockets. The seedling occupies an actual collision tile, respects original tree and reserved-feature spacing, and progresses through three growth stages over three forward island days. A mature tree produces renewable fruit using the existing drop and regrowth rules. Up to 32 player-planted trees fit the compact orchard.
- DW29 stores sorted two-byte tile/stage entries and a planting ledger; rejects forged stages, gaps, duplicates, spacing violations, overlap with the explorer, and impossible inventory. Genuine DW28 fish donations migrate. 136 Rust, 33 Node, and 81 browser checks per path passed; world 5,430/5,430 lines, 1,166/1,166 branches; WASM 1,222/1,222 and 68/68.

## v0.67.0 — relocate young fruit trees

- A facing shovel can lift a young tree into one potted-sapling pocket slot, preserving its exact growth stage; the old site becomes a hole. Replant in a valid facing hole without consuming another sunpear. The portable tree pauses growth and survives reload; full pockets, occupied pot slot, and invalid spacing leave state unchanged. Mature trees are not movable in this slice.
- DW30 adds one bounded portable stage byte and checks total planted fruit against live plus carried trees, requiring a legitimate shovel. Genuine DW29 saplings migrate. 139 Rust, 34 Node, and 82 browser checks per path passed; world 5,600/5,600 lines and 1,210/1,210 branches; WASM 1,234/1,234 and 70/70.

## v0.68.0 — player-directed dawnbell garden beds

- Plant a harvested dawnbell into a real facing hole to establish a reusable custom bed (up to 16). Water by hand or watering can; observed rain also waters new beds. The next forward island day blooms a watered custom bed, and harvesting yields a dawnbell while retaining the empty bed for future tending.
- DW31 stores sorted sparse custom bed entries and a flower planting ledger, validates ground and tile overlap, and preserves real DW30 carried-sapling snapshots. 142 Rust, 35 Node, and 83 browser checks per path passed; world 5,848/5,848 lines and 1,278/1,278 branches; WASM 1,251/1,251 and 72/72.

## v0.69.0 — clear empty custom flower beds

- The shovel can restore an empty custom garden bed to grass. Growing and blooming flowers are protected until harvested; clearing frees a custom-bed slot without refunding the original flower or altering lifetime discovery totals. Ordinary starter beds remain unchanged.
- DW32 records removed beds separately from lifetime plantings and validates active bed counts. Genuine DW31 garden snapshots migrate. 144 Rust, 36 Node, and 84 browser checks on each path passed; world 5,939/5,939 lines and 1,298/1,298 branches; WASM 1,258/1,258 and 74/74.

## v0.70.0 — earned landscape permit and persistent packed-earth paths

- Buy a one-time landscape permit for 300 earned island coins. The ledger derives the debit from ownership; insufficient funds and repeat purchase never change currency. P enables a dedicated landscape mode, stowing ordinary tools; Interact lays or erases the facing clear grass tile. Paths are walkable, render in both original views, and prevent digging until erased.
- DW33 adds permit ownership and a compact 1,024-bit path map. Reload preserves paths and balance but leaves landscape mode off; validates earnings, ownership, and conflicting terrain. Genuine DW32 cleared garden data migrates. 147 Rust, 37 Node, 86 browser checks on each web path passed with world coverage 6,144/6,144 and 1,358/1,358; WASM 1,290/1,290 and 76/76.

## v0.71.0 — three original landscape materials

- Cycle packed earth, flagstone, and boardwalk with K or the landscape palette. Applying another material replaces the facing tile, and applying the same material erases it. Both renderers distinguish the materials through original colors and patterns.
- DW34 stores two compact material bitplanes and migrates genuine DW33 earth paths. All 149 Rust, 38 Node, and 87 browser checks per path passed; world coverage 6,225/6,225 lines and 1,376/1,376 branches; WASM 1,307/1,307 and 78/78.

## v0.72.0 — landscape-aware minimap

- The north-up minimap reflects painted paths, planted tree stages, and custom garden beds. Its cached terrain is rebuilt only after landscape edits, forward island days, or an imported snapshot, not on ordinary walking. The accessible legend reports actual path, tree, and custom bed counts.
- All 149 Rust, 38 Node, and 88 browser checks on each web path passed; Rust world and WASM line/branch coverage remain 100%. No snapshot format change.

## v0.73.0 — inspectable island atlas

- Open a full island atlas from the minimap. Select any tile by touch, mouse, or keyboard arrows to inspect the terrain, path material, planted tree, or resident/cottage landmark. The player remains in the same place while the modal is open; closing restores ordinary controls.
- All 149 Rust, 39 Node, and 89 browser checks on each web path passed, with both Rust components at 100% lines and branches. No snapshot change.

## v0.74.0 — purchase and place an original cedar bench

- The cottage counter sells a unique cedar bench for 200 earned island coins. Purchasing reserves a real pocket slot, deducts once, and refuses insufficient funds or full pockets. Place from pockets on a facing empty grass tile without a hole, path, or collision with the explorer. Both original renderers show the bench, and the atlas locates it.
- DW35 adds a two-byte furniture location and validates the earned-currency ledger, ownership, capacity, collision, and terrain on load. A genuine DW34 boardwalk snapshot retains its path. All 151 Rust, 40 Node, and 91 browser checks per path passed; world coverage 6,399/6,399 lines, 1,432/1,432 branches; WASM 1,324/1,324 and 80/80.

## v0.75.0 — recover and relocate outdoor furniture

- Face a placed bench and use Pick up (keyboard F or controller Y) to restore its one real pocket slot. Full pockets leave it untouched. Place it at another suitable tile without another debit or duplicate. Reserve the cottage's south approach for access to the counter and indoors; a rejected placement preserves inventory, currency, and terrain.
- Fixed the atlas button being obstructed by the new contextual pickup hint. No snapshot format change. All 153 Rust, 40 Node, and 92 browser checks on each path passed; world coverage 6,461/6,461 lines and 1,442/1,442 branches; WASM 1,358/1,358 and 80/80.

## v0.76.0 — rotate outdoor furniture in four directions

- Face the cedar bench with empty hands and use Interact to turn it clockwise. Both original renderers use the same precomputed bench geometry, and the atlas identifies its orientation. Rotation survives relocation and reload without a new purchase or collision changes.
- DW36 adds a bounded orientation byte, rejects invalid and unowned rotations, and migrates a genuine DW35 bench with its original default heading. All 155 Rust, 41 Node, and 93 browser checks per path passed; world coverage 6,519/6,519 lines and 1,458/1,458 branches; WASM 1,370/1,370 and 82/82.

## v0.77.0 — sit on outdoor furniture

- Walk into the front of a cedar bench with hands free to sit. Continued movement toward the bench keeps the resting pose; move away or interact to stand, and tool changes also stand safely. The shared world preserves a collision-safe standing anchor, so reload never traps the player. Both original renderers display the resting avatar.
- No save format change. All 156 Rust, 41 Node, and 94 browser checks per path passed; world coverage 6,611/6,611 lines and 1,476/1,476 branches; WASM 1,380/1,380 and 82/82.

## v0.78.0 — earn a larger cottage

- Pay 500 earned island coins once at the cottage counter to expand the actual walkable room from 6 × 5 to 8 × 7 tiles. The doorway, floor, wallpaper, furniture positions, collision boundaries, and two arrangements use the new dimensions. The upgraded room and exact interior position survive reload without a second debit.
- DW37 records expansion ownership and validates combined purchases against earned currency; genuine DW36 indoor snapshots retain their original dimensions and position. A 3D test also verifies seated actor updates without rebuilding static terrain. All 158 Rust, 42 Node, and 96 browser checks per path passed; world coverage 6,709/6,709 lines, 1,494/1,494 branches; WASM 1,402/1,402 and 84/84.

## v0.79.0 — expanded cottage material chest

- The upgraded cottage includes a real chest with a shared 100-material capacity. Face it to store or withdraw exact quantities of shells and twigs. Deposits and withdrawals are atomic, respect pocket capacity, and preserve harvested material provenance. The chest has original artwork and collision, and stored items cannot be spent from pockets.
- DW38 records two stored counts; load rejects invalid capacity, unsupported ownership, and forged materials. Genuine DW37 expanded cottages migrate. All 160 Rust, 43 Node, and 97 browser checks per path passed; world coverage 6,873/6,873 lines and 1,534/1,534 branches; WASM 1,418/1,418 and 88/88.

## v0.80.0 — keep harvested garden materials in home storage

- The same chest now stores dawnbells and sunpears alongside shells and twigs using its shared capacity. Transfers keep harvested, sold, gifted, and planted counts distinct, and stored garden materials are unavailable for planting or gifting until withdrawn.
- DW39 adds two stored quantities, validates garden provenance, and migrates a genuine DW38 stored-shell snapshot. All 162 Rust, 44 Node, and 98 browser checks on each path passed; world coverage 6,939/6,939 lines and 1,542/1,542 branches; WASM 1,420/1,420 and 90/90.

## v0.81.0 — home storage for wildlife and fossils

- The upgraded home chest now accepts both original fish, fossils, cedarwings, and amber moths, in addition to its four material types. Wildlife and fossils have a compact separate section. Stored finds retain their lifetime discoveries, cannot be sold or donated until withdrawn, and share the same 100-item storage budget.
- DW40 adds five stored quantities, validates retained catches and fossil records individually, and migrates genuine DW39 garden storage without loss. All 164 Rust, 45 Node, and 99 browser checks per path passed; world coverage 7,049/7,049 lines and 1,550/1,550 branches; WASM 1,422/1,422 and 92/92.

## v0.82.0 — original interior decor palettes

- Purchase a 180-coin decor kit once to choose Original, Sea Glass, or Evening Ochre inside either cottage size. The palettes change original wallpaper, trim, floorboards, drapes, and rug artwork without affecting furniture collision or room position. Selection survives reload.
- DW41 adds a bounded ownership/palette byte, rejects unfunded or invalid decor, and migrates genuine DW40 wildlife storage. All 166 Rust, 46 Node, and 100 browser checks per path passed; world coverage 7,125/7,125 lines, 1,570/1,570 branches; WASM 1,439/1,439 and 94/94.

## v0.83.0 — invite a second original neighbor

- After expanding the cottage, invite Mira Sedge, an original amber hare with lavender clothing. She occupies a clear east-island site chosen from a bounded set; existing landscaping, furnishings, and holes are protected. Both renderers and the island atlas distinguish Mira from Alder.
- Mira has distinct weather/time-sensitive dialogue and independent daily friendship. Existing players are not forced to invite her; genuine DW41 decorated cottage snapshots migrate unchanged. DW42 validates her site and greeting history. All 168 Rust, 47 Node, and 102 browser checks per path passed; world coverage 7,316/7,316 lines and 1,630/1,630 branches; WASM 1,471/1,471 and 96/96.

## v0.84.0 — independent neighbor gifting

- Mira accepts shells, dawnbells, and sunpears, with distinct responses and a preference for sunpears. Alder and Mira can each receive one genuine pocket item per island day after a greeting. Gifts never credit the sale ledger, and storage does not count as pocket inventory.
- DW43 tracks Mira's independent last-gift day and validates both histories against the shared consumed-material ledger. Real DW42 greeting snapshots migrate without using the day's gift. All 170 Rust, 48 Node, and 103 browser checks per path passed; world coverage 7,477/7,477 lines, 1,664/1,664 branches; WASM 1,478/1,478 and 98/98.

## v0.85.0 — optional daily neighbor errand

- After greeting Mira, explicitly accept her coastal shell errand, then deliver a real retained shell. She rewards 100 island coins and two friendship points; the shell leaves pockets and cannot be sold, gifted, or reused. Acceptance and completion persist through reload, and repeat delivery or time rollback cannot duplicate rewards.
- DW44 adds accepted/completed day keys and a completed count; validates dates, shell provenance, and the requirement that sales funded the expanded cottage before errand rewards. Genuine DW43 gift history migrates. All 172 Rust, 49 Node, and 104 browser checks on each path passed; world coverage 7,624/7,624 lines and 1,702/1,702 branches; WASM 1,500/1,500 and 100/100.

## v0.86.0 — rotating daily requests for shell or twig

- Mira's requested material varies by island day. A shell delivery earns 100 coins, and a twig delivery earns 80; each requires explicit acceptance, one real pocket item, and the same once-per-day completion rule. Accepted requests retain their agreed item and reward through reload, including genuine DW44 accepted shell errands on even-numbered days.
- DW45 records the accepted kind and separate twig deliveries; validates reward, material provenance, expiry, and aggregate counts. All 174 Rust, 50 Node, and 105 browser checks per path passed; world coverage 7,734/7,734 and 1,728/1,728; WASM 1,512/1,512 and 102/102.

## v0.87.0 — renewable rock harvesting

- Strike a facing rock using the twig shovel to loosen a stone, then pick up the actual loose object. Up to three strikes per rock per forward island day; a pending stone blocks another strike, and full pockets leave the drop intact. Both original renderers show the loose material; pockets stack stones in tens.
- DW46 packs rock hit and drop state into three bitplanes and validates lifetime stones against the shovel and actual terrain. Genuine DW45 completed twig errands migrate unchanged. The bounded backup limit grows to 8,192 hex characters (new snapshots are 4,748 characters). All 178 Rust, 51 Node, and 106 browser checks per path passed; world coverage 7,976/7,976 lines and 1,784/1,784 branches; WASM 1,565/1,565 and 106/106.

## v0.88.0 — earned stone economy and home storage

- Collected stones now sell for 25 island coins, either separately or in a reviewed mixed sale. The expanded cottage can store stacks of stone within the shared 100-item budget. Stored or already sold stones cannot be sold twice.
- DW47 records sold and stored stones; load checks the exact harvest balance and migrates a genuine DW46 stone snapshot. All 181 Rust, 52 Node, and 107 browser checks per path passed; world coverage 8,074/8,074 lines and 1,798/1,798 branches; WASM 1,572/1,572 and 108/108.

## v0.89.0 — craft a stone axe and harvest renewable timber

- Turn three real twigs and two harvested stones into a stone axe at the cottage workbench. The axe has a real pocket slot, a distinct held model, keyboard V and normal tool cycling. Strike a mature tree to release wood; pick up each loose piece, up to three per tree per forward island day. The starter axe does not fell trees, and full pockets leave drops intact.
- DW48 validates the axe recipe's consumed stone/twig provenance and three compact wood-state bitplanes. Genuine DW47 stone sale history migrates. All 185 Rust, 53 Node, and 109 browser checks per path passed; world coverage 8,436/8,436 lines and 1,888/1,888 branches; WASM 1,670/1,670 and 114/114.

## v0.90.0 — earned timber economy and shared storage

- Harvested wood can be sold individually or in a reviewed mixed sale for 30 coins per piece, or transferred into the expanded cottage's shared storage. The ledger prevents spent or stored wood from being sold again.
- DW49 adds wood sale and storage provenance; genuine DW48 timber history migrates. All 188 Rust, 54 Node, and 110 browser checks per path passed; world coverage 8,544/8,544 lines, 1,904/1,904 branches; WASM 1,677/1,677 and 116/116.

## v0.91.0 — craft and place a coastal lantern

- Three harvested wood pieces and one stone now make an original coastal lantern at the workbench. It occupies one pocket slot, can be placed on clear grass, appears in both renderers and the atlas, and can be picked up without duplication or payment. Placement respects player clearance, paths, other furniture, and the cottage approach.
- DW50 adds compact persistent furnishing location and material accounting; genuine DW49 wood sale history migrates. All 190 Rust, 55 Node, and 112 browser checks per path passed; world coverage 8,770/8,770 lines, 1,966/1,966 branches; WASM 1,721/1,721 and 118/118.

## v0.92.0 — interactive coastal lantern lighting

- Switch the placed lantern on or off with the normal interaction control. An original warm glow responds to island time in both renderers; WebGL uses a bounded light uniform, so switching does not upload terrain geometry again. Picking up furniture switches it off.
- DW51 preserves the light state and rejects impossible illuminated pocket items; genuine DW50 placed lantern migrates unlit. All 191 Rust, 56 Node, and 113 browser checks per path passed; world coverage 8,814/8,814 lines, 1,980/1,980 branches; WASM 1,735/1,735 and 120/120.

## v0.93.0 — searchable island landmark directory

- The atlas now lists actual cottage, residents, and owned outdoor furniture, with case-insensitive search and direct tile inspection without moving the player. Held furniture is marked in pockets, installed lanterns report lit/unlit, and uninvited neighbors are not fabricated.
- All 191 Rust, 57 Node, and 114 browser checks on each path passed, including real keyboard search, selection, and invitation state. Rust world and WASM line and branch coverage remain at 100%.

## v0.94.0 — lifetime island milestones

- The nature journal now includes ten original achievements, progress bars, and an actual completion tally based on the shared simulation's verified lifetime ledger. Selling a resource never erases progress. There is no reward or claim yet; that is a separate transaction.
- All 192 Rust, 58 Node, and 115 browser checks on each hosting path passed; world coverage 8,866/8,866 lines, 1,982/1,982 branches; WASM 1,749/1,749 lines, 120/120 branches.

## v0.95.0 — claim earned island stamps

- Complete an island milestone and explicitly claim one original island stamp, independent of island coins. Each of the ten claims is unique; repeating the action, reloading, or importing prior saves cannot create duplicate claims.
- DW52 records the claim mask and rejects unearned or unknown bits; the genuine DW51 earned-progress snapshot migrates without granting stamps. All 193 Rust, 59 Node, and 116 browser checks per path passed; world coverage 8,922/8,922 lines, 1,998/1,998 branches; WASM 1,766/1,766 lines, 122/122 branches.

## v0.96.0 — redeem a stamp for an original wardrobe

- Redeem one earned, unspent island stamp at the cottage counter for a four-palette wardrobe. Switch between Original, Kelp Green, Berry, and Twilight inside the cottage; the outfit is reflected in the 2D actor and 3D actor without new geometry, and never spends island coins.
- DW53 records the wardrobe and validates the spent stamp. Genuine DW52 claim history retains its available stamp. All 195 Rust, 61 Node, and 117 browser checks per path passed; world coverage 8,998/8,998 lines, 2,022/2,022 branches; WASM 1,783/1,783 lines, 124/124 branches.

## v0.97.0 — redeem stamps for expanded pockets

- Spend two earned, unspent stamps at the cottage counter to permanently expand from twenty to thirty real inventory slots. The shared engine enforces the new bound for every harvest, recipe, retrieval, and storage transfer. The wardrobe and pocket upgrade cannot spend the same stamp twice.
- DW54 validates aggregate stamp spending and restores a genuinely full thirty-slot native state. Genuine DW53 wardrobe history migrates with twenty slots until upgraded. All 197 Rust, 62 Node, and 118 browser checks on each path passed; world coverage 9,089/9,089 lines, 2,040/2,040 branches; WASM 1,796/1,796 lines, 126/126 branches.

## v0.98.0 — game-only photo mode

- Open a photo studio with a paused island or cottage, preview the original scene, select any outdoor camera framing, and download the actual game canvas as PNG. The photo contains no desktop or other browser content, never moves the player, and never changes the persisted framing. The 3D capture redraws immediately to avoid exporting a cleared WebGL back buffer.
- All 197 Rust, 63 Node, and 120 browser checks per path passed, including the real PNG signature and nonempty WebGL pixels. Rust world and WASM line and branch coverage remain at 100%.

## v0.99.0 — native deterministic replay adapter

- A dependency-free native Rust replay executable accepts bounded text inputs on stdin and returns canonical portable island bytes on stdout. Seed, saved snapshot, day, fixed-step controls, and pickup commands share the existing simulation. Invalid commands and oversized workloads fail without a snapshot.
- `printf 'seed 42\nstep 100 0 1 10\npickup\n' | cargo run --locked -q -p driftwillow-replay` is a reproducible native smoke test. Exact native/WASM byte parity passed in the Node suite; this is a headless native foundation, not the desktop graphical client.
- All 201 Rust, 64 Node, and 120 browser checks per path passed; original Rust gates stay at 100%, and the new replay component is gated at 212/212 lines and 14/14 branches, including the actual instrumented executable.

## v0.100.0 — prevent stale browser tabs from overwriting saves

- The browser holds one origin-scoped Web Lock for the island writer. Each autosave, explicit save, pagehide flush, and reviewed backup replacement compares the exact stored baseline while that lock is held. Other tabs can play separately and export their drafts, but cannot overwrite newer progress. Browsers lacking safe locking retain local export and clearly indicate that saving is unavailable. This protects cooperating current versions; old versions that ignore the lock are not guaranteed concurrent-write protection.
- The portable Rust snapshot format is unchanged. Real same-profile two-tab tests verify earned wardrobe/stamp progress and reviewed backup protection, plus independent draft export. All 201 Rust, 66 Node, and 122 browser tests per path passed; all three Rust component gates remain at 100% line and branch coverage.

## v0.101.0 — first raw-wgpu native graphical client

- An optional native winit/raw-wgpu client now links on Linux ARM64 using the same world simulation, original depth-tested geometry, rolling-ground camera presets, fixed-step movement, basic pickup/tree interactions, resize, and focus-loss pause. Static terrain is uploaded only when an interaction changes the scene; camera and actor are driven by small uniforms. No webview, external engine, or physical window rehearsal is claimed. Native UI, full gameplay, time, and save integration remain future work.
- The desktop scene component passed 184/184 line and 2/2 branch coverage. Native-feature Clippy, shader validation, and actual local ARM64 binary linking passed; cached cargo audit exited successfully. Hosted CI now includes native feature lint/tests, but no hosted run or release is claimed at this development checkpoint.
- All 203 workspace Rust tests, the additional native shader test, 66 Node tests, and 122 browser checks per path passed. Other Rust component gates remain at 100% line and branch coverage.

## v0.102.0 — verified native offscreen render

- The graphical window and an explicit `--render-test` mode now share the same GPU scene, pipeline, depth buffer, camera uniforms, and two geometry draws. The offscreen mode creates no window, captures only its synthetic texture in memory, and checks repeat-frame equality, camera and movement changes, and opaque nonblank colors.
- The actual Omarchy ARM64 executable rendered on the integrated GPU with the GL backend: 46 distinct opaque colors and all three frame invariants passed. Native-feature Clippy, WGSL validation, and linkage passed. All 203 workspace Rust, 66 Node, and 122 browser tests on each path passed; all four Rust component line/branch gates remain at 100%. Physical window interaction and public releases remain unverified.

## v0.103.0 — native portable saves with a single writer

- The native client opens an OS-appropriate local island file or an explicitly chosen `--island FILE`. It uses the same canonical hex and validated snapshot bytes as the browser and headless replay. A per-file OS lock excludes another cooperating writer, exact baseline comparison rejects external changes, same-directory temp write/sync/rename protects the previous save, and damaged snapshots are retained. F5 saves, F12 exports a unique independent draft; focus loss or close saves changed progress, and failed close requires a second intentional close to discard it.
- File and stream tests exercise actual lock contention, corrupt files, conflicts, portable save equality, failure cleanup, and draft export. The ARM64 native feature Clippy, WGSL validation, linkage, and offscreen GPU smoke passed. All 205 workspace Rust tests, 66 Node, and 122 browser checks per path passed. World 9,107/9,107 lines, 2,046/2,046 branches; WASM 1,796/1,796 and 126/126; replay 200/200 and 8/8; desktop 359/359 and 14/14.

## v0.104.0 — native local-island clock and seasonal lighting

- The native client's idle loop samples local civil time once per second, applies the shared 05:00 island-day boundary and rain watering, and saves real day transitions. It never rewinds the authoritative island day. Actual day phase and forecast adjust a small lighting uniform and sky color; seasonal grass and gameplay changes rebuild terrain, while unchanged observations do not request redraw.
- The native-only maintained Time dependency obtains local offsets without affecting the dependency-free shared engine. An initial Chrono candidate was removed after the advisory database flagged it unmaintained; the final cached cargo audit exited successfully without warnings. `--clock-test` reported the actual Omarchy local civil day and minute (matching PST), and the offscreen GL GPU smoke verified an additional nighttime lighting image change.
- All 207 workspace Rust tests, the native shader test, 66 Node, and 122 browser checks per path passed. World, WASM, replay, and desktop retain 100% line and branch coverage (desktop 472/472 lines, 20/20 branches).

## v0.105.0 — native island details follow saved state

- Native meshes now show actual path materials, garden stages, fruit, dropped branches, stones and wood, insects, distinct resident details, bench orientation, lantern light, and saved coat colors. Native interaction rebuilds geometry after pickup, tending, shaking, or switching furniture, and after movement scares an insect. No generated or external assets were added.
- Verified 208 workspace Rust tests, separate native-feature Clippy, tests and build, genuine ARM64 integrated-GPU GL readback (49 opaque colors), 66 Node tests, and 122 browser tests per root and Pages path. All four Rust coverage gates remain 100% (desktop 637/637 lines, 42/42 branches).

## v0.106.0 — original native HUD

- The raw-wgpu native client now draws local civil time, coins, occupied pocket slots (rather than item quantity), camera mode, context action, pause, and dirty-save state with an original tiny bitmap font. The HUD is a separate screen-space, depth-free pass, cached by visible state and viewport; movement does not upload HUD geometry unless the actual displayed facts change. Resize preserves the full panel, including narrow windows.
- The actual offscreen GL test checks opaque world frames, camera, movement, night lighting, HUD composition, unchanged-HUD buffer reuse, and paused-state changes without affecting the lower world image. Verified 210 workspace Rust tests, native-feature tests/Clippy/linkage, 66 Node, and 122 browser tests per path; four coverage gates remain 100% (desktop 803/803 lines, 48/48 branches).

## v0.107.0 — native pockets and tool use

- I opens a keyboard-driven pocket modal with actual 20 or 30 slots, stack quantities, bounded selection, and equipped tool status. Arrow navigation, Enter equip/stow, and Q/X owned-tool cycling use the authoritative Rust pocket/tool transactions. Modal and focus loss clear movement; closing the modal requires fresh input. Native context actions can cast/reel fish, catch insects, dig, water, and cut wood; fixed simulation ticks advance fishing while stationary, with redraw only on movement or visible status changes.
- Tests craft and toggle every tool with real inventory, verify a redeemed 30-slot save, and exercise the actual native GPU modal render. Verified 212 workspace Rust tests, native-feature Clippy/tests/linkage, 66 Node, 122 browser tests per path, and 100% all four Rust component gates (desktop 964/964 lines, 50/50 branches). Physical live-control testing remains unverified.

## v0.108.0 — native workbench

- B opens the cottage workbench only while facing it. The raw-wgpu panel displays owned materials, exact costs for six recipes, and authoritative readiness (ready, owned, missing materials, unavailable, or full). Up/Down select, Enter crafts using the shared atomic transactions, and B/Escape closes without movement.
- Unit tests verify unavailable and duplicate requests leave the world unchanged, and craft all six recipes. Native feature Clippy/tests/build and genuine GL GPU readback verified the workbench panel. All 213 workspace Rust, 66 Node, and 122 browser checks per path passed; four Rust coverage gates remain 100% (desktop 1,080/1,080 lines, 52/52 branches).

## v0.109.0 — native cutaway cottage

- The native renderer recognizes the actual indoor scene, including imported saves; draws the separate 6×5 or expanded 8×7 room with furnishings, walls, door marker, and owned decor; and uses a stable, flat, fitted camera centered on the room rather than the outdoor rolling projection. The avatar uses its actual indoor coordinates; movement reuses static geometry. E enters/exits or rests/stands at the proper location, R changes the layout, V changes owned decor, and O changes owned outfits.
- Authentic DW36/DW37 imported room fixtures exercised the same native GPU pipeline, checking different room images, motion without a mesh upload, and expanded geometry. Tests cover original and expanded layouts, decor palettes, and projection. Verified 214 workspace Rust, native feature Clippy/tests/build/readback, 66 Node, and 122 browser cases per path; all four component coverage gates 100% (desktop 1,236/1,236 lines, 54/54 branches).

## v0.110.0 — native reviewed trade

- T opens the cottage trade counter. Ten saleable kinds show actual retained quantities, exact quotes, selected state, and current fictional coin balance. No items are selected initially. Up/Down selects a row, Space marks it, and Enter commits the selected kinds through the shared atomic sale. Empty rows cannot be selected, and changed quotes or unavailable counter positions reject the transaction without mutations.
- Authentic retained-shell and timber saves exercised actual sales, duplicate and stale quote refusal, location checks, and exact ledger increases. Native GPU readback verified the trade panel differs from the other menus. All 215 workspace Rust, 66 Node, and 122 browser tests per path passed; four component coverage gates remain 100% (desktop 1,365/1,365 lines, 66/66 branches). Cached RustSec audit reported no advisories or warnings.

## v0.111.0 — native island improvements

- U at the cottage opens a native improvement counter, showing actual coins, stamps, cost, and readiness for cedar bench, cottage expansion, decor, landscape permit, wardrobe, and pocket expansion. Preview evaluates shared transactions on copies; only Enter on a chosen row spends the real ledger, and duplicate or unavailable purchases fail.
- Tests gathered and sold actual shells over three forward island days, verified all four coin purchases, both stamp purchases, and no preview mutation. Native Clippy/tests/linkage and integrated-GPU offscreen rendering passed. All 216 workspace Rust, 66 Node, and 122 browser tests per path passed; four Rust component line and branch gates at 100% (desktop 1,479/1,479 lines, 72/72 branches).

## v0.112.0 — native field journal and exhibits

- J opens the native journal, using all ten actual lifetime milestone thresholds, eligibility, claimed status, and unspent stamp balance. Arrow selection and Enter claim a genuine reward once through the shared ledger. Tab opens the five-specimen exhibit page, showing discoveries and the actual donated/empty states; E at the cottage shelf opens that page directly. No invented discoveries, donation, or reward.
- Authentic earned-milestones and donated fossil snapshots verify one-time claims and actual cabinet display. Native feature Clippy/tests/build and integrated GPU readback verified distinct journal and exhibit pages. All 217 workspace Rust, 66 Node, and 122 browser cases on each path passed. Four default Rust component gates remain 100% (desktop 1,570/1,570 lines and 84/84 branches). Native development controls and architecture documentation are current.

## v0.113.0 — native placement, planting, and landscape controls

- Selecting actual pocket furniture, a potted sapling, sunpear, or dawnbell offers explicit place/plant rather than equip; the shared rules reject an invalid facing tile or unavailable item and consume inventory only on success. Native geometry rebuilds after placement. P toggles the earned landscape permit, 1/2/3 select the actual earth/stone/boardwalk material, and E edits a valid tile or fills a facing hole; the HUD shows active material and blocked targets.
- Genuine older placed-bench, lantern, carried-sapling, and earth-path receipts verified conservation, pickup/replacement, replanting, and material replacement. Native feature and actual GPU smoke, 218 workspace Rust, 66 Node, and 122 browser tests per path passed. Four Rust coverage gates remain 100% (desktop 1,664/1,664 lines and 86/86 branches). Native controls documentation updated.

## v0.114.0 — native collection donations

- The exhibit tab now shows actual lifetime discoveries, retained quantities, occupied exhibits, and donation readiness. At the cottage counter select one of five kinds and explicitly donate one through the shared ledger; no coins are granted. Outside the counter the panel is informational. Displayed specimens cannot be redonated.
- Tests caught day and night fish using actual simulation ticks, donated authentic fossil/cedarwing/ambermoth receipts, rejected unavailable and duplicate requests, and proved previews leave the save unchanged. Native feature and GL GPU readback confirmed donation status redraw; 219 workspace Rust, 66 Node, and 122 browser tests per path passed. All four Rust coverage gates remain 100% (desktop 1,764/1,764 lines, 96/96 branches).

## v0.115.0 — native expanded home chest

- E at the actual expanded cottage chest opens transfer review: eleven material kinds, retained and stored counts, total 100-item capacity, selected quantity, direction, and actual readiness. Up/Down selects; Left/Right adjust by one, PageUp/PageDown by ten, Tab switches direction, and only Enter transfers. Shared location, source, storage, and pocket capacity rules remain authoritative.
- Authentic shell, garden, and wildlife cupboard receipts exercised withdrawals and redeposits with exact save equality and previews without mutation. The GL integrated GPU readback verified a visible chest count change. All 220 workspace Rust, native Clippy/tests/build, 66 Node, and 122 browser tests per path passed; all four default Rust coverage gates remain 100% (desktop 1,884/1,884 lines,100/100 branches).

## v0.116.0 — native neighbor conversations and errands

- E opens an original contextual conversation with the actual facing Alder or Mira, earning the shared greeting once per forward day. The panel displays friendship, selectable shell/dawnbell/sunpear gifts, and Mira's offered/accepted/completed errand, kind, and exact reward; the shared engine validates all gifts and deliveries. The improvement counter also offers a free, explicitly selected invitation after cottage expansion.
- Tests used real collected shell gifts, both residents' authentic historical saves, a fresh accepted shell errand with the exact 100-coin delivery, one-time reward checks, and invitation without a balance debit. Native feature and genuine GL GPU readback confirmed the greeting state redraw. All 221 workspace Rust, 66 Node, and 122 browser checks per path passed; all four default Rust gates remain 100% (desktop 2,064/2,064 lines,122/122 branches).

## v0.117.0 — one native menu and input command path

- Replaced seven concurrent modal option fields and duplicate event branches with one tagged menu, semantic directional/confirm/close commands, and a single keyboard-equivalent input path. One overlay owns input, previous overlays are cleared, and focus or close clears motion; held auto-repeat or synthetic focus presses cannot resume movement. Save and separate draft keys remain available. Actual transactions return changed/rebuild flags, avoiding unrelated rebuilds.
- Pure tests cover every menu and command, exclusivity, blocked requests, and genuine crafting, equipment, trade, stamp, shop, chest, and resident operations. Native feature and GPU smoke passed. All 223 workspace Rust, 66 Node, and 122 browser tests per path passed; four coverage gates remain 100% (desktop 2,292/2,292 lines,126/126 branches).

## v0.118.0 — native standard controller adapter

- Pinned MIT/Apache-2.0 gilrs 0.11.2 in the optional native client only; a blocking event worker forwards changed, bounded controller snapshots to its own winit event loop and does not redraw on idle polls. Analog vectors use a 15% dead zone, keyboard presence takes precedence, and a neutral observation is required after focus, menu or pause transitions, disconnect, and identity changes. Standard button positions invoke the same semantic input path for movement, interaction, pickup, run, camera, tools, and all menu navigation, including cottage workbench/trade/shop access.
- Pure tests cover every mapped action, neutral/reconnect/identity gating, opposed D-pad behavior, analog range, and keyboard priority. Actual Omarchy controller backend initialization succeeded (0 attached controllers). Native feature and genuine GL GPU smoke passed; physical controller behavior remains unverified. All 225 workspace Rust, 66 Node, and 122 browser tests per path passed; 100% four Rust gates (desktop 2,476/2,476 lines and 150/150 branches). Ten target-scoped locked dependencies added; cached 1,722-advisory RustSec audit of 264 entries passed with no warnings. Hosted Linux CI declares libudev development headers; no local install or physical testing.

## v0.119.0 — native source-owned net brace and actor pose

- A fresh interaction press with an equipped net braces the explorer; only release from the same keyboard or controller source swings. A competing source, repeated/stale release, focus/menu/pause transition, controller detach, or equipment change cancels rather than catching. Shared movement slowdown, inventory, and wildlife rules remain authoritative. The original carried and raised net meshes are cached separately from terrain; changes upload only the small actor buffer and the HUD explains when to release.
- Source-owned gesture tests checked cancellation, duplicate release, competing inputs, and a real cedarwing catch; standard controller snapshots now expose fresh release edges. Genuine integrated GPU readback verified carry/brace/cancel frame changes, unchanged terrain identity, and identical cancelled/carried image. All 227 workspace Rust, feature-enabled native checks, 66 Node, and 122 browser tests per path passed; all four default Rust coverage gates 100% (desktop 2,583/2,583 lines,164/164 branches). No physical controller or window interaction claim.

## v0.120.0 — explicit physical controller profiles

- Switch-style is now the reference-oriented default in both clients: physical right interacts/confirms, bottom runs/backs out, top opens pockets, and left picks up/marks. Xbox-style remains an explicitly selectable option with its own positional mapping. Browser selector persists separately from the island snapshot; native F8 changes the session profile and HUD label. Changing profile cancels gestures, clears motion, and requires neutral before a fresh input; browser pads must report Standard Gamepad mapping.
- The official W3C positional mapping and Nintendo controller diagram informed the documented distinction without copying assets. Pure tests cover both profiles and neutral/remap edges. Actual browser synthetic-position tests verify Switch top/pickup buttons, persisted Xbox selection, and changing layout mid-net hold cancels without a catch until fresh neutral and press/release. Native feature and GL smoke passed. All 228 workspace Rust, 67 Node, and 124 browser cases per deployment path passed; all four default Rust gates remain 100% (desktop 2,675/2,675 lines,166/166 branches). No physical-controller validation.

## v0.121.0 — original avatar details and authoritative facing

- The native avatar has original procedural facial landmarks and cap details. A two-value normalized model orientation in the existing per-draw uniform rotates the actor to its actual eight-way indoor/outdoor facing without reuploading actor or terrain geometry. The uniform grows from 48 to 64 bytes, retaining the camera and indoor flat projection; terrain always uses identity rotation.
- Tests verify every eight-way orientation and neutral fallback, normalized basis, and original bounded mesh. Actual integrated-GPU GL readback verifies east/west images differ while both actor and terrain buffers remain unchanged. 52 opaque colors in the standard scene. All 229 workspace Rust, native feature Clippy/tests/build, 67 Node, and 124 browser cases each path passed; four default coverage gates at 100% (desktop 2,715/2,715 lines,168/168 branches).

## v0.122.0 — native actor tools and resting anchors

- Original procedural rod, watering can, shovel, stone axe, and net are selected from the actual equipped tool; posture uses the actual indoor bed/bench rest state. A distinct seated silhouette and render-only furniture anchor place the avatar on the real seat without shifting the authoritative collision-safe position or save. Actor mesh changes are cached by outfit, tool, brace, and rest state; terrain and facing remain independently cached.
- Tests use genuine imported bench and cottage receipts, actual walking/rest transitions, original tool meshes, and safe resting anchors. The same integrated-GPU native renderer verified standing/sitting images differ while terrain buffer identity remains unchanged. All 230 workspace Rust, native feature Clippy/tests/build, 67 Node, and 124 browser checks per path passed; four default Rust gates remain 100% (desktop 2,833/2,833 lines,186/186 branches).

## v0.123.0 — reproducible native release frame benchmark

- The uninstrumented optimized native app now runs a deterministic 1280×720 scene, after 32 warm-up frames, using 240 individually completed frames, the actual renderer and HUD, and a final nonblank texture readback. CPU encoding/submission and command-completion timings are separate; a three-process runner reports whole-process CPU and peak RSS.
- On Omarchy Linux ARM64 with integrated GL, actual median completion was 0.443–0.640 ms, p99 2.287–2.709 ms; peak RSS 97,136–97,216 KiB, executable 6,167,160 bytes. See benchmarks.md for all samples and limitations. Both debug and release GPU smoke passed. 231 workspace Rust tests, native feature Clippy/tests, 67 Node, and 124 browser cases per deployment path passed; all four default Rust gates remained 100% (desktop 2,870/2,870 lines,188/188 branches).

## v0.124.0 — native island atlas

- M or D-pad up opens an original full-island read-only atlas outdoors. The actual 32×32 world produces terrain, three path styles, landmarks, Alder and Mira, garden, trees, fixtures, and resource tiles; white player marker and a separately movable inspected tile. Arrow/D-pad movement is bounded and alters only the menu selection, not the save or simulation. Consecutive equal tiles become a single opaque screen-space quad, and unchanged HUD content is cached.
- Tests use actual generated and previously saved islands, verify bounds and distinct marker appearance, and compare real GL readbacks after moving selection, keeping terrain geometry cached. 233 workspace Rust tests, native feature Clippy/tests/build, 67 Node, and 124 browser cases per path passed. All four default coverage gates are 100% (desktop 3,148/3,148 lines,200/200 branches).

## v0.125.0 — browser controller menu navigation

- Standard-mapped pads now open the journal (Select) and outdoor atlas (D-pad up), pause/resume with a fresh Start press, navigate enabled and visible gameplay controls with the D-pad, confirm the focused control with the profile-specific interact button, and close with Back/Pockets/Start. Atlas D-pad updates only the inspected tile. Backup and photo file actions remain explicit pointer/keyboard interactions; controller input may close them. The shared neutral gate clears held gestures and requires fresh input across focus, device, profile, pause, and modal changes. No per-frame button-array copy is needed.
- Real browser tests use synthetic positional pads and actual saved islands: inspect atlas selection without replaying a held open press, open/close journal, pause/resume after fresh neutral, and place a carried bench once through a focused control with exact reload. 233 workspace Rust, 68 Node, and 126 browser cases per path passed. Four default Rust coverage gates stay at 100%. No physical-controller claim.

## v0.126.0 — direct tool selection from browser pockets

- Actual carried tools now display Equip or Stow directly in pockets, outdoors only. The same authoritative shared Rust tool toggle runs, the selected button retains focus after redraw, the equipped state is visible, and no stack is consumed. Equipment posture remains transient as before; inventory ownership is saved. Controller focus order includes the new controls.
- Fixed the atlas and photo dialog focus-loss edge case: they close before pause, so the next fresh resume cannot be trapped underneath a modal. Tests exercise real rod selection and casting, the controller bench placement after the additional tool button, and actual focus-loss/modal transitions. 233 workspace Rust, 68 Node, and 128 browser tests per path passed. Four default Rust coverage gates remain 100%.

## v0.127.0 — optional local SQLite revision store

- Added an independent server crate with bundled SQLite via rusqlite 0.44.0; the browser, shared simulation, and native client do not link the server. A bounded named slot stores only a validated canonical island snapshot and monotonically increasing revision. Expected zero creates an absent slot, and an atomic conditional UPDATE rejects stale revisions. Legacy saves migrate through the same authoritative loader.
- Tests exercise distinct slots, corrupted input and database state, two actual SQLite connections, stale writer rejection, persistent close/reopen, and failure to open invalid paths. Three server tests raise workspace total to 236; server coverage is 147/147 lines and 18/18 branches, and all five default Rust component gates remain 100%. Cached RustSec audit scanned 272 entries without warnings. 68 Node and 128 browser tests per path passed. No network listener or account model yet.

## v0.128.0 — authorized local island service boundary

- A separate local-instance API requires an explicitly supplied 256-bit bearer secret before any slot lookup or write. Format is validated, equal-length decoded token bytes use the maintained subtle 2.6.1 comparison, and the token has no debug/display representation or SQLite persistence. Unknown slots and bad inputs cannot leak through unauthenticated API calls. This is a local-instance access boundary, not a public cloud account or multiplayer identity model.
- Tests use only synthetic tokens and the actual SQLite store, rejecting missing, malformed, incorrect, and duplicate/stale writes without changing the saved revision. Authenticated reads and compare-and-set updates succeed. 237 workspace Rust, 68 Node, and 128 browser tests per path passed; server 250/250 lines and 28/28 branches, all five default Rust component gates 100%. Cached RustSec scanned 273 dependencies without warnings. No network listener yet.

## v0.129.0 — optional ConnectRPC and Axum island transport

- Isolated optional server feature uses official ConnectRPC 0.10.0 generated Rust messages and service stubs, Axum 0.8.9, Buffa 0.9.2, and Tokio 1.55.1. Original proto schema and checked-in descriptor regenerate identically with local protoc; other hosts do not need protoc merely to compile. JSON and protobuf unary requests use the same local authenticated SQLite store, with duplicate authorization rejected, 16 KiB request/message limits, at most eight blocking store jobs, and sanitized errors. No listener is started by any game client.
- Actual Axum handler tests verify unauthorized reads/writes, malformed and duplicate headers, revision conflicts, body-size limits, internal failure/queue bounds, and generated protobuf roundtrips with JSON cross-read. Default workspace 237 Rust tests; feature-enabled server seven tests (three additional), 68 Node, and 128 browser tests per path. All five default and RPC-enabled component gates 100%; server feature coverage 532/532 lines and 30/30 branches. Cached dependency audit scanned 319 entries without warnings. No public service or TCP process launch yet.

## v0.130.0 — opt-in loopback server executable

- The optional server now runs as an explicit command with database path, port, and separately supplied local-instance bearer secret. It binds IPv4 loopback only and uses Tokio's current-thread runtime while SQLite jobs remain bounded and off the async worker. Startup never creates a database with invalid or missing authorization configuration, never chooses a default token, and prints only the bound local address.
- Integration tests launch two real isolated server processes on ephemeral loopback ports, parse actual HTTP/1.1 chunked Connect JSON responses, reject unauthorized requests, store an island, terminate and reopen the process, and verify exact retained revision/snapshot. Invalid configurations fail closed. Both fixture processes are stopped; no persistent test service. Default 237 Rust tests, feature-enabled 242 Rust cases including two executable integrations; 68 Node and 128 browser tests per deployment path. Five component gates remain 100% with and without RPC (server feature 532/532 lines,30/30 branches). The small OS-only main entrypoint is covered by separate executable integration rather than source instrumentation, like the native window entrypoint. Cached audit 319 entries without warnings.

## v0.131.0 — shared native mobile session core

- Added a dependency-free mobile crate over the existing Rust world engine. It owns up to eight independently allocated island sessions with monotonically allocated, non-reused 64-bit handles. Native-facing frame facts include actual indoor/outdoor position, facing, room dimensions, tick, coins, inventory capacity, active tool, and rest state. Bounded tile queries use the same packed ground/feature encoding as the browser. Closed, unknown, full, and exhausted handles fail without colliding or changing a live world.
- Tests compare 120 real fixed simulation steps against the engine, independently preserve another session, inspect all 32×32 tiles, restore a genuine earlier expanded-cottage save with the exact 8×7 room and position, and reject invalid saves without mutation. Two new Rust tests make 239 default cases (244 with RPC and executable checks), 68 Node, and 128 browser cases per path. Six component coverage gates (including mobile 167/167 lines and 16/16 branches) pass both default and RPC-enabled verification. No additional third-party dependencies; cached audit 320 entries clean. Swift/Metal and Kotlin adapters remain subsequent work; no real phone validation yet.

## v0.132.0 — versioned native mobile C ABI

- Added a dependency-free versioned C-compatible bridge over the shared bounded mobile session registry (fixed-width frame layout, monotonic process-local handles, synchronized access, movement, tile queries, and portable snapshot copy/restore). Snapshot length queries and short buffers never write; exact-size buffers contain the same hex as the browser and desktop. Invalid UTF-8, lengths, saves, and stale/invalid handles fail closed. Pointer validity is an explicit native-caller contract; the bridge never retains a caller pointer.
- An independent C11 host harness compiled and linked against both the actual dynamic and static Rust libraries on Linux ARM64 and verified frame fields, bounded copies, independent handles, and exact 5,564-byte restore. The Linux CI harness repeats both links. 240 default Rust tests (245 with RPC/executable tests), 68 Node, and 128 browser cases per path passed. Six component gates remain at 100% in both modes (mobile 300/300 lines,32/32 branches). Cached RustSec audit scanned 320 entries without warnings. This is a host ABI check, not iOS/Android hardware testing.

## v0.133.0 — native Swift island adapter

- Added the original Swift wrapper and C module map, owning exactly one Rust session with explicit close/deinit, fixed native frame facts, movement, tile inspection, and Foundation Data portable snapshot import/export. Swift keeps no separate game state or retained Rust pointers.
- Actual Swift 6.4.4 on Linux ARM64 linked the native Rust dynamic library, ran two independent sessions, validated bounded tiles and fixed-tick movement, restored the exact 5,564-byte snapshot across them, rejected invalid data without changing state, and closed handles. The same test passed Swift 6 language mode with warnings treated as errors; a macOS Intel host bridge check is configured in the existing CI matrix (not yet run). No iOS/Metal or phone/device validation is claimed. 240 default Rust tests (245 with RPC/executable), 68 Node, and 128 browser cases per path passed. All six Rust coverage gates remain at 100% default and feature-enabled; cached RustSec audit 320 entries clean.

## v0.134.0 — native Kotlin and JNI island adapter

- Added an independent Kotlin JVM/Android-ready owner for the Rust island handle, with an original JNI adapter over the versioned C ABI. Native frame facts populate a caller-owned reusable fixed-size array rather than allocate an object per frame; JNI snapshot transfer is explicitly bounded, with no retained JVM memory pointers or critical-array lock around Rust calls. Handle close is idempotent.
- Actual Kotlin 2.5.0/JDK 27 host on Linux ARM64 linked and invoked the native libraries, verified the exact 5,564-byte portable save, reusable frame arrays (including rejected short buffers), independent movement, invalid snapshot rejection, bounded capacity, stale/closed handle behavior, and exact restore. Compiler targets JVM 17 and warnings are errors; intended native access is explicit in the host-only JVM command. The Linux CI step fetches the original JetBrains compiler distribution with its pinned official SHA-256, only into runner temporary storage; no local installation occurred. C static/dynamic and strict Swift 6 hosts also passed. 240 default Rust tests (245 with RPC), 68 Node, and 128 browser tests each path passed. Six default and RPC-enabled gates 100%, cached RustSec audit 320 entries clean. Android device/app packaging and UI are subsequent work.

## v0.135.0 — native mobile bulk outdoor-map snapshot

- An authoritative read-only 32×32 map now transfers 1,024 packed outdoor terrain/feature tiles in one call through the C ABI, Swift adapter, and Kotlin/JNI adapter. The caller retains reusable arrays, avoids 1,024 individual foreign-boundary calls and registry locks on a full map fetch, and receives all tiles from one world observation. Null or short buffers return size without writing in C; Swift and Kotlin reject short buffers, and invalid handles cannot write. This is an API call-count improvement, not a measured wall-time speedup.
- Tests compare every tile in the bulk snapshot with the same individual shared-world lookup, keep an extra sentinel unchanged, verify the original save is not mutated, and check real C static/dynamic, strict Swift 6, and Kotlin/JNI hosts. 242 default Rust tests (247 with RPC/executable), 68 Node, and 128 browser cases per path passed. Six per-component Rust gates remain 100% in default and RPC builds (mobile 352/352 lines,38/38 branches); cached RustSec audit 320 entries clean.

## v0.136.0 — native mobile pickup, tool selection, and context hints

- Added real mobile pickup and owned-tool cycling through the existing Rust World, plus authoritative facing/context hints. Moved the stable pickup result codes into the shared engine rather than duplicating the browser's mapping; WASM and native adapters now use the same result semantics. Invalid handles are distinct from legitimate zero (nothing/hands) and cannot modify a session.
- Tested a genuine facing shell harvest against the authoritative World and verified exact saved inventory, then restored a real earlier shovel fixture and compared forward, reverse, and neutral cycling and hints. C static/dynamic, strict Swift 6, and Kotlin/JNI hosts invoke the same native actions. 243 default Rust tests (248 with RPC/executable), 68 Node, and 128 browser tests per path passed; all six component gates remain at 100% in both modes (world 9,120/9,120, WASM 1,785/1,785, mobile 414/414 lines and 38/38 branches). No additional third-party dependencies.

## v0.137.0 — native mobile civil clock, weather, and daily progression

- Native sessions now accept explicit, validated Gregorian local civil observations and return a fixed-width clock snapshot: date, minute, authoritative forward-only island day, lighting phase, season, deterministic island weather, and actual new-day/rain-water effects. Since the device supplies civil time, no external weather service or clock-dependent simulation code is required. Older observations cannot duplicate the daily reset or water a newer day's garden; separate sessions retain independent clocks. Clock observations are not saved as transient UI state.
- Real game tests observe the 04:59→05:00 island-day transition, reject rollback duplication, and create an actual dawnbell sprout on a deterministic rainy day, water it once, then bloom the next day. Native C, Swift 6 (Gregorian calendar plus explicit local timezone), and Kotlin/JNI (local civil date-time) host tests verify clock boundaries, invalid observations, and independent sessions, alongside exact portable save restore. 244 default Rust tests (249 with RPC/executable), 68 Node, and 128 browser tests per path passed. All six coverage gates remain 100% in default and RPC-enabled runs (mobile 541/541 lines and 40/40 branches). No physical device test claimed.

## v0.138.0 — source-owned mobile net gesture

- Mobile press and hold braces an actually equipped net and returns a unique monotonically allocated gesture token; only the exact held token can release and swing. A repeated press, stale/wrong token, cancellation, switched tool, restored island, closed session, and exhausted token sequence cannot trigger a catch. Neutral tool cycling preserves a legitimate hold. Swift and Kotlin expose the same C bridge functions for future touch/controller use.
- A real mobile session restores the genuine previous net/catch fixture, finds a reachable cedarwing on a seeded forward day, tests stale/wrong release and cancellation, then catches exactly one new insect on a fresh hold/release. The save remains valid and capture count exact; tool switch/restore/overflow checks prevent stale catch. C static/dynamic, Swift6, and Kotlin native host checks verify unavailable-net behavior. 245 default Rust tests (250 with RPC/executable), 68 Node, and 128 browser cases per path passed; all six default/feature coverage gates 100% (mobile 691/691 lines,54/54 branches). No extra dependencies or real device claims.

## v0.139.0 — native equipped-tool dispatch

- Shared authoritative tool feedback for fishing, watering, digging, timber harvesting, and path building, with net hold/release still exclusively token-owned. Stable native result codes and reusable Kotlin result arrays. Tested actual silverfin catch, flower watering, fixture-equivalent shovel, axe, path, and net behavior.
- Native C static/dynamic, Swift6 and Kotlin JNI host tests passed; 247 default Rust tests (252 with RPC/executable), 68 Node, and 128 browser cases per path; all six coverage gates 100% (mobile 812/812 lines,58/58 branches). No new dependencies or physical-device claims.

## v0.140.0 — native bare-handed interaction

- Native interaction uses authoritative world context and stable feedback kinds: cottage entry/exit, furniture, garden, fruit/tree, Alder/Mira greeting, bench rotate/stand, lantern, and hole fill. An equipped tool or path mode cannot accidentally fire a bare-handed action. Actual fixtures, world actions, and native host adapters tested.
- 249 default Rust tests (254 with RPC/executable), 68 Node, and 128 browser cases per path; six coverage gates 100% (mobile 960/960 lines,68/68 branches), C static/dynamic, Swift6, and Kotlin JNI host tests passed. No physical-device claim.

## v0.141.0 — native reusable pockets and guarded selection

- All 30 possible pocket slots can be read in one packed copy to reusable native storage, preserving the authoritative item/count ordering. Selecting a slot checks the reviewed packed kind/count before applying a tool, furniture, fruit/flower, or potted tree action. Empty, out-of-range, unsupported, stale selections and repeat placement never consume a different item; a real tool switch invalidates an outstanding net gesture.
- Actual crafted tools, portable placement and replant fixtures, exact persistence, and gesture cancellation tested. 252 default Rust tests (257 with RPC/executable), 68 Node, and 128 browser cases per path; six coverage gates 100% (mobile 1121/1121 lines,82/82 branches). C static/dynamic, strict Swift6, and Kotlin JNI hosts passed. No real mobile device claim.

## v0.142.0 — native workbench preview and craft

- Six original recipes (rod, can, shovel, net, axe, and lantern) share the exact Rust transaction and feedback encoding with the existing WASM client, including material and capacity checks, already-owned, unavailable, and invalid-recipe results.
- Real workbench recipes are crafted once, exact inventory changes are checked, previews are non-mutating, and rejected/duplicate attempts leave the world unchanged. 253 default Rust tests (258 with RPC/executable), 68 Node, and 128 browser cases per path; six coverage gates 100% (world9128/9128, WASM1780/1780, mobile1191/1191 lines and82/82 branches). C static/dynamic, Swift6, and Kotlin JNI host tests pass.

## v0.143.0 — shared original native scene component

- Extracted existing tested terrain meshes, avatars, cottage, projection, clock visuals, and pure movement helpers into the small internal scene crate. The raw-wgpu desktop client reexports the same interface, while future native mobile renderers can reuse it without wgpu/winit or OS dependencies.
- All 253 default Rust tests (258 with RPC/executable), 68 Node, and 128 browser cases per path pass. Seven component gates remain 100%, including new scene 793/793 lines and 54/54 branches, desktop 2355/2355 lines and 146/146 branches. Native desktop feature checks and real offscreen render readback pass. No new third-party dependencies or physical device claims.

## v0.144.0 — shared rolling camera frame

- Scene crate now owns the complete original desktop terrain/actor camera uniforms and background color, including the fixed-center indoor view and native actor anchor. The desktop draws from the same shared computation that future mobile renderers will call. Tested all three outdoor views, actual movement, day/night lighting, indoor independence from outdoor view and aspect-ratio changes.
- 254 default Rust tests (259 with RPC/executable), 68 Node, and 128 browser cases per path; seven component coverage gates remain 100%. Native feature checks and actual offscreen GL readback passed; no mobile GPU or physical-device claims.

Scene coverage: scene lines: 848/848 (100.00%) scene branches: 56/56 (100.00%)

## v0.145.0 — coherent native mobile camera bridge

- Native mobile now calls the same scene crate camera frame as raw-wgpu desktop: sky RGB plus exact 16-float terrain and actor uniforms from one observed shared world, civil time, view, and viewport. Stable C struct, Swift wrapper, and reusable Kotlin/JNI 35-float buffer; invalid handles and invalid views are rejected.
- Actual host tests compare all three views with the shared scene and confirm real movement changes the actor camera without rebuilding geometry. 255 default Rust tests (260 with RPC/executable), 68 Node, and 128 browser cases per path, seven component gates 100% (mobile1273/1273 lines82/82 branches, scene848/848 lines56/56 branches); C static/dynamic, strict Swift6, Kotlin JNI. No real mobile device or GPU claim.

## v0.146.0 — bounded pinned mobile geometry

- Native clients can prepare one exact original terrain/cottage and actor mesh observation, query byte sizes and the 24-byte vertex stride, then copy into caller-owned writable storage. A new preparation or restore invalidates the old token; ordinary movement does not regenerate or reallocate pinned geometry. Terrain and actor mesh sizes are bounded at 4 MiB and 128 KiB per session.
- Tests compare real shared outdoor and cottage meshes byte-for-byte, reject oversize meshes, prove immutable geometry across motion, token replacement/restore/overflow rejection, and no writes for short, invalid, or stale native buffers. 258 default Rust tests (263 with RPC/executable), 68 Node, and 128 browser cases per path, seven coverage gates 100% (mobile1444/1444 lines96/96 branches). Actual C static/dynamic and existing Swift6/Kotlin host tests pass. No real device claim.

## v0.147.0 — real Swift and Kotlin pinned vertex copy

- Swift uses caller-owned Data for the pinned geometry bytes; Kotlin/JNI writes only into a direct ByteBuffer with enough capacity. Both retrieve immutable terrain/actor sizes, stride, and token from the same Rust session, preserve short/invalid buffers, and reject the old revision after another preparation. Native host tests exercise real terrain bytes, short actor buffer, stale token, and Kotlin heap buffer rejection. README and roadmap now document native host evidence and the remaining phone-app work.
- 258 default Rust tests (263 with RPC/executable), 68 Node, and 128 browser cases per path; seven coverage gates 100% (mobile1444/1444 lines96/96). C static/dynamic, strict Swift6, and Kotlin/JNI actual hosts passed. No real mobile GPU/device claim.

## v0.148.0 — original native GLES3 island renderer rehearsal

- Android-target OpenGL ES 3.0 vertex and fragment shaders consume the same original terrain, cottage, avatar, and rolling camera used by raw wgpu. GLES clip-depth conversion preserves the shared camera projection. A real surfaceless EGL host renders depth-tested pinned Rust geometry, compares terrain/background and avatar visibility, walks and changes camera without reallocating the mesh, and restores an actual saved cottage.
- The host test uses in-memory readback only; no screen or image is saved. Hosted Linux CI is configured to compile and execute this same native GLES harness. 258 default Rust tests (263 with RPC/executable), 68 Node, and 128 browser cases per path; all seven component coverage gates 100%. C/Swift/Kotlin native hosts passed. This is real GLES host rendering, not yet an Android APK or physical phone validation.

GLES3 native shader rendered pinned geometry: terrain=244883 actor=1358 moving=94218 camera=114607 indoor=345600 changed pixels, no still saved

## v0.149.0 — deterministic native mobile fixed-tick driver

- The shared Rust mobile session advances fixed 60 Hz ticks from monotonic elapsed nanoseconds, preserving fractional timing without float rounding. A stalled frame advances at most six ticks; pause/focus reset discards fractional progress and cancels held net; restore resets driver phase.
- Actual Rust tests compare 60 native-driven steps to 60 direct authoritative steps, cap a huge elapsed interval, verify substep/pause/restore and net cancellation, and exercise the C ABI for invalid handles and run codes. 261 default Rust tests (266 with RPC/executable), 68 Node, and 128 browser cases per path; seven coverage gates 100%, C/Swift/Kotlin host tests and GLES3 real readback pass.
mobile lines: 1553/1553 (100.00%)
mobile branches: 100/100 (100.00%)

## v0.150.0 — native platform frame-driver adapters

- Swift and Kotlin/JNI now submit bounded monotonic elapsed intervals to the same exact Rust 60 Hz engine, with explicit reset for focus loss, pause, or rebase. Host tests verify that partial intervals do not advance a tick, reset discards that phase, and negative Kotlin elapsed values are rejected. No duplicate platform simulation is introduced.
- 261 default Rust tests (266 with RPC/executable), 68 Node, and 128 browser cases per path; seven coverage gates 100%. Actual C/Swift/Kotlin native hosts and headless GLES rendering passed, with no physical phone claim.

## v0.151.0 — original native positional controller edges

- Added physical-position input masks with Switch-style and Xbox-style profiles matching the existing desktop/web semantics, fresh press/release, held run, once-per-press pocket/pickup/camera/pause/tool cycle, and neutral rearming after loss of control or profile change. Bounded native analog axis conversion uses the same 0.15 dead zone and rejects nonfinite values.
- Real Rust tests check both profiles, hold/release, neutral rearm, unknown bits, and analog boundary values. 263 default Rust tests (268 with RPC/executable), 68 Node, and 128 browser cases per path; all seven coverage gates 100%. C, Swift, Kotlin, and real GLES hosts passed. This is shared native control logic prior to application dispatch.
mobile lines: 1653/1653 (100.00%)
mobile branches: 110/110 (100.00%)

## v0.152.0 — authentic native controller action dispatch

- Standardized held-button snapshots now trigger actual Rust island actions on fresh edges. The mobile gate prioritizes menu/pause (suppresses run, camera, and gameplay), requires neutral at launch/profile switch/restore, dispatches equipped tools and bare-handed context separately, and preserves token ownership so controller releases cannot swing an externally held net.
- Real tests exercise startup neutral, pickup, context, cycle, menu/pausing, held-net ownership, cancellation, path/shovel fixtures, and both profiles. 264 default Rust tests (269 with RPC/executable), 68 Node, and 128 browser cases per path; seven coverage gates 100% (mobile1784/1784 lines132/132 branches). Actual C/Swift/Kotlin hosts and native GLES headless rendering pass. Platform UI and physical gamepad/device verification remain subsequent work.

## v0.153.0 — selective native vertex refresh and zero-rebuild movement

- Native sessions now distinguish static scene changes from actor pose changes. A moving avatar can keep its same pinned geometry/token while camera uniforms update; actor-only tool/net pose changes keep the terrain buffer allocation. Day/season, scene edits, actual insect flee, and restore invalidate the appropriate mesh. A bounded update failure retains the last valid snapshot. A new C refresh report exposes terrain/actor upload flags while preserving previous explicit snapshot APIs.
- Actual tests compare 60 consecutive movement steps with identical mesh token and pointer, driver motion, shift to a new island day, tool/net pose changes, real bench pickup/placement and stale selection, restore, capacity failure, and invalid session/token. Seven coverage gates at 100%; native C/Swift/Kotlin hosts, headless GLES, Node, and both browser paths pass.
mobile lines: 2016/2016 (100.00%)
mobile branches: 150/150 (100.00%)

## v0.154.0 — native selective refresh adapters

- Swift and Kotlin/JNI expose the native refresh report: unchanged revision means no vertex upload; new reports explicitly identify terrain/cottage and actor changes. Kotlin reuses five fixed words, and Swift receives the same versioned C result. The strict host harnesses check actual unchanged scene token and zero upload mask.
- All seven coverage gates remain at 100% (mobile2016/2016 lines150/150 branches); C static/dynamic, Swift6, Kotlin/JNI and GLES rendering, Node, and both browser paths pass. Physical mobile GPU/device testing remains pending.

## v0.155.0 — native positional control feedback ABI

- Swift and Kotlin/JNI can now submit the same physical-button masks, profile selection, and normalized analog axis to the real Rust controller dispatcher. A reusable report has independent validity flags for pickup, interaction, catch, and tool result, preserving legitimate zero results. Modal and pause priority, neutral startup/profile, and stale release protections remain shared across platforms.
- Actual Rust/C/Swift/Kotlin host checks exercise initial held-input rejection, fresh interaction, modal priority, profile changes, and invalid handles. Seven coverage gates 100%; headless GLES host, Node, and both browser paths pass. Physical controller/device validation remains separate.
mobile lines: 2087/2087 (100.00%)
mobile branches: 150/150 (100.00%)

## v0.156.0 — native Android visual submission gate

- The pure Kotlin draw planner caches one reusable 35-float camera observation and viewport. It requests a draw only on first presentation, changed native terrain/actor flags, camera or viewport changes, or explicit invalidation; successful presentation commits the state. A stationary simulation tick needs no redraw or vertex upload.
- Actual Kotlin host checks use real shared Rust camera and geometry observations, stationary tick, different camera, dirty actor, resize, and explicit invalidation. All seven coverage gates remain 100%; Rust, native C/Swift/Kotlin, real headless GLES, Node, and both browser paths passed. Android-specific Surface lifecycle and physical GPU tests remain separate.

## v0.157.0 — original native Android interaction feedback

- Native Android presentation translates stable authoritative item, pickup, fishing, digging, watering, net, path, neighbor, furniture, and pocket results into concise original player-facing language. The strings remain presentation-only; no game rules are duplicated. Tool and placement failures are not reported as successful.
- Actual Kotlin host checks verify distinct item labels and meaningful success/failure messages. All seven Rust coverage gates remain 100%; native hosts, GLES rendering, Node, and both browser paths pass.

## v0.158.0 candidate — native Android surface and debug APK assembly

- Added original native Kotlin Activity and GLES surface consuming shared Rust controls, fixed ticks, camera and selective vertex buffers. Touch holds, positional gamepad edges, local AtomicFile saves (damaged prior saves retained), pause/neutral gating, native pockets, and original feedback stand separate from the simulation. No WebView and no network permission.
- Added pinned Gradle/AGP/NDK/SDK instructions and scoped hosted x64 Linux debug APK assembly workflow covering arm64-v8a and x86_64. This branch-only validation does not open a PR or deploy/publish. The Omarchy host gates (Rust, C/Swift/Kotlin bridge, actual GLES readback, coverage and both browser paths) passed. Native Android application SDK compilation is pending the hosted exact-head run; do not count this candidate as fully verified or claim an installable app until that run succeeds.

### v0.158.0 hosted Android assembly verified

- Exact candidate head adf2a497db119eb98166e0c71ace15ed91ec3eda, hosted run [53207121158](https://github.com/intrepion/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/actions/runs/53207121158), completed successfully. Installed SDK API 36 (explicit fallback when package index did not list API 37 under the expected name), exact NDK r30 30.0.16248370, checksum-pinned Gradle 9.6.0, AGP 9.5.3, JDK 17.
- Actual debug APK Driftwillow-debug.apk was assembled and its ZIP contained both arm64-v8a and x86_64 native Rust and JNI libraries, original shader assets, and classes.dex. Reported size 1.9 MiB; SHA256 c74cc970303b172c81a4d7db244ea45577101c2a00ec8c66c7099cf23087a248. No release signing, upload, install, or physical Android device verification.

## v0.159.0 candidate — native iOS SwiftUI/MetalKit surface

- Original native SwiftUI and MetalKit client shares Rust fixed ticks, positional controller profiles, neutral input and source-owned gestures, selective terrain/actor buffers, and the rolling camera. Native surface uses the original Metal shader, app-only atomic saved bytes, and touch/pocket controls. No WebView, original assets only.
- Exact local gates: C/Swift/Kotlin native bridge hosts, original GLES rehearsal, Swift source syntax, coverage and both web paths pass. Scoped Intel Mac hosted compilation will attempt an unsigned iPhoneOS arm64 binary and Metal library using existing Xcode SDK and Rust static archive. Do not count this candidate as fully verified until actual hosted SDK compilation succeeds; no IPA, signing, deployment, or physical Apple device claims.

### v0.159.0 hosted native iOS compilation verified

Exact candidate head f69e5f93f6cfe371a59d45ffe1670e79ba93eb1f; [hosted Intel Mac build](https://github.com/intrepion/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/actions/runs/53207561387) passed unsigned iPhoneOS arm64 application and Metal shader compilation and bundle checks. No device installation, signing, or distribution claimed.

## v0.160.0 — reproducible native mobile release benchmark

- Checked-in C release workload and runner script exercise the real fixed-tick native controller path, a coherent portrait camera, and selective mesh refresh from 6,000 deterministic steps in each of three runs. Exact semantic regression assertion: no unnecessary mesh refresh during ordinary walking. Reports source/platform, library bytes, dependency graph, initialization, nearest-rank median/p95/p99/max and process RSS. Hosted Linux CI executes the same benchmark; no nonrepresentative timing thresholds.
- Local native C/Swift/Kotlin/GLES real host checks, all seven Rust coverage gates, Node, and both web browser paths passed. CPU measurements exclude GPU drawing and physical display latency.
frames=6000 ticks=6000 updates=0 terrain_bytes=366912 actor_bytes=10368 initial_us=167.17 median_us=0.167 p95_us=0.209 p99_us=0.209 max_us=7.458 peak_rss_kib=2096
frames=6000 ticks=6000 updates=0 terrain_bytes=366912 actor_bytes=10368 initial_us=138.46 median_us=0.167 p95_us=0.209 p99_us=0.209 max_us=6.583 peak_rss_kib=2096
frames=6000 ticks=6000 updates=0 terrain_bytes=366912 actor_bytes=10368 initial_us=142.33 median_us=0.167 p95_us=0.209 p99_us=0.209 max_us=35.459 peak_rss_kib=2096

## v0.161.0 candidate — current Android SDK discovery and native display polish

- Recognize the dotted Android 37.0 SDK platform package (while retaining explicit API36 fallback), select minor-level zero for API37, and retain exact NDK/Gradle and both ABI checks. Android 30+ layout honors system bar and display cutout insets; real authoritative bite hint now prompts the player to interact at the right moment.
- All local Rust/coverage, C/Swift/Kotlin/GLES, Node and both browser paths passed. Hosted Android APK assembly for the exact candidate remains the final verification step; no device or release claim.

## v0.162.0 — shared island improvement and landscape transactions

- Desktop and native session quotes now share one catalog, price list, and authoritative transaction dispatcher. Read-only quotes cannot spend coins or stamps; every purchase revalidates the live counter, funds, and ownership.
- The mobile engine exposes landscape authorization, active mode, material, and target preview; switching modes cancels any owned net gesture and never changes another session. Real earned-shell fixtures cover valid purchases, stale quotes, repeat rejection, and unchanged geometry on an invalid selection.
- All seven local coverage gates, Rust tests, native host bridges, GLES, and both browser suites verified. v0.161 also passed exact hosted Android APK assembly (run 53208258627, actual SDK API 37 platforms;android-37.0, NDK 30.0.16248370, both ABIs; APK SHA256 5b170eb03d7dd9aa27b2645a5c0cb124f585732ce45fc160176508e6b1646a35). Physical devices remain untested.

## v0.163.0 — native improvement and landscaping bridge

- Add bounded C ABI, Swift, and Kotlin/JNI adapters for authoritative improvement prices, read-only readiness, explicit purchases, stamp balance, landscape permission/mode/material/target, and material selection. Invalid handles use the existing sentinel; older ABI functions are unchanged.
- Actual Swift and Kotlin hosts restore the same earned boardwalk save, enter landscaping, select boardwalk, exit, and restore their original independent save byte-for-byte. Native C static and dynamic host receipts, both browser paths, and all seven coverage gates passed.

## v0.164.0 candidate — Android island improvements and landscaping menus

- Native Android presents seven live improvement quotes and actual balances. Purchases require explicit confirmation; current eligibility is revalidated on the Rust render owner, and unavailable or canceled choices do not spend anything. A landscape panel lets the player start/finish authorized mode and pick packed earth, flagstone, or boardwalk.
- Modal input and canceled selections use the existing neutral gate. Presentation labels were exercised through the Kotlin host, and all Rust, bridge, shader, and browser checks passed. Exact hosted Android SDK assembly still verifies the real application candidate before counting the milestone; no physical device claim.

## v0.165.0 — native reviewed trades, exhibits, and milestone rewards

- Share the authoritative cottage counter rules for single-kind sales, explicit reviewed totals, stale-quote rejection, and irreversible one-specimen donations. Exact fixed-price kind prevents aggregate-quote collisions; selling or donating a retained item twice cannot create coins.
- Expose island milestones, capped goal progress, and one-time stamp claims through the C ABI, Swift, and Kotlin/JNI bridges. Host tests check sentinels and genuine saved files cover exact retained finds, zero-coin donations, changed quotes, and repeated claims.
- Local Rust, C/Swift/Kotlin, GLES, both browser paths, and all seven 100% coverage gates passed. Prior v0.164 Android app passed exact hosted SDK assembly (run 53209290014), without physical device testing.

## v0.166.0 candidate — Android trade, collection, and island journal

- Native Android now has actual counter sales and donations, ten earned island milestones with goal progress, and stamp claims. Explicit confirmation reviews the single-kind total or one specimen; the Rust owner revalidates the selection. The compact menu row leaves the island view available.
- Pure Kotlin menu models use live native session values. A real fossil-at-counter save proves that opening the menu changes no bytes, donation consumes one specimen with no reward, stale price is rejected, and the donated specimen remains displayed. A real earned-milestone save proves claim status changes only after explicit authoritative claim.
- All local gates and host tests passed. Exact hosted Android SDK assembly verifies this application candidate before counting the milestone; physical phone testing is not claimed.

## v0.167.0 candidate — iOS crafting, trade, improvement, landscape, and journal menus

- Native SwiftUI and MetalKit island now exposes real workbench recipes, improvement quote confirmations, path materials and modes, trade confirmations, one-specimen donations, and ten milestone reward entries. The HUD reports coins, stamps, and pockets; formatting runs only when values change. Backgrounding closes modal state and requires a fresh input.
- Presentation-only Swift menu models run against the genuine Rust session. The shared fixture review proves no changes merely from opening, one donation, stale sale rejection, and one earned claim with persisted state. C/Swift/Kotlin bridges, shaders, all seven 100% coverage gates, and root/Pages browser suites passed.
- The preceding exact Android candidate passed actual hosted SDK assembly. Exact hosted Intel Mac iPhoneOS ARM64 compilation is required to verify this candidate, without claiming signing, distribution, or physical phone testing.

## v0.168.0 — native reviewed neighbor gifts and errands

- The shared native session now exposes a coherent current-neighbor review with daily key, original dialogue index, friendship, three gift previews, and optional errand status/kind/reward.
- A gift must still target the same neighbor and gameplay day; an errand must still match the reviewed day, status, and kind. Real gathered shells verify one-time gifts and deliberate acceptance versus delivery, with no accidental second payout or stale confirmation.
- All seven component coverage gates, Rust, C/Swift/Kotlin, GLES, and both browser paths passed. The prior iOS native app compiled on hosted Intel Mac for unsigned iPhoneOS ARM64; no device or distribution claim.

## v0.169.0 — native neighbor review adapters

- Add a versioned 11-field C ABI snapshot, bounded JNI caller-owned arrays, and Swift/Kotlin confirmations carrying the exact reviewed neighbor/day or errand/day/status/kind.
- Real Mira accepted-errand saves test stale acceptance, wrong resident, and byte-exact restoration through both native hosts. Invalid and undersized arrays are checked without writing beyond caller bounds; older ABI calls remain compatible.
- Rust, native C static/dynamic, Swift, Kotlin/JNI, GLES, all seven 100% coverage gates, and both browser paths passed.

## v0.170.0 candidate — native Android neighbor conversations

- Interacting with an actual nearby resident opens the original contextual greeting, friendship indicator, three reviewed gift options, and Mira's accepted/offered daily errand. Gift or delivery needs explicit confirmation; stale day, resident, kind, or phase cannot consume an item or pay coins.
- Pure Kotlin menu host reviews a real accepted-errand save, verifies the delivery option and dialogue, and restores the prior exact snapshot. All local Rust, native hosts, coverage, GLES, and browser paths passed.
- Exact hosted Android SDK assembly verifies the actual candidate before counting; no physical phone testing claimed.

## v0.171.0 candidate — iOS original neighbor dialogue and reviewed gifts

- Native iOS opens a contextual resident conversation only after interacting with an actual nearby neighbor. Original dialogue, friendship, gifts, and daily errand acceptance/delivery are exposed through SwiftUI with explicit review and confirmation.
- The Swift menu host reviews the same genuine accepted-errand fixture, verifies Mira's delivery status, rejects absent nearby residents, and preserves exact saved state. Backgrounding clears the menu and requires fresh input. Rust, C/Swift/Kotlin, GLES, all seven coverage gates, and both browser paths passed.
- Prior Android neighbor candidate passed exact hosted SDK assembly; actual hosted iPhoneOS ARM64 compilation is required before counting this candidate. No physical phone or signed/distributed build claim.

## v0.172.0 — reviewed native home chest transactions

- Native engine presents exact held/stored quantities for all eleven supported materials and bounded 100-item chest occupancy. The review fingerprint packs source, destination, and total counts without a hash collision; transfer rechecks actual chest context and rejects changed values before mutating.
- Four genuine portable fixtures prove preview leaves bytes unchanged, withdrawal/deposit inverse restores exact state, and stale, malformed, or out-of-context operations do not transfer.
- All local Rust, native C/Swift/Kotlin, GLES, both browser paths, and seven 100% coverage gates passed. Prior iOS neighbor candidate passed exact hosted native compilation without device claims.

## v0.173.0 — bounded native chest adapters

- Add an allocation-bounded 24-word C review, JNI caller-owned arrays, Swift/Kotlin exact expectation construction, preview and reviewed transfer. Null/short output never writes beyond the caller's buffer; invalid direction and handles are rejected.
- Both native hosts restore a genuine stored-shell save, confirm read-only preview, withdraw one, reject the stale quote, deposit one with the new review, and recover the original bytes. All local Rust tests, native hosts, GLES, both browser paths, and seven 100% coverage gates passed.

## v0.174.0 candidate — Android home chest quantity controls

- Interacting with the expanded cottage's actual chest opens all eleven materials with held/stored counts and exact 100-item occupancy. Choose a direction, review the bounded quantity in a native number picker, and explicitly transfer; exact reviewed counts, location, and capacity are revalidated by Rust.
- Pure Kotlin host reviews a genuine stored-shell fixture, verifies real transfer then rejection of stale contents, and restores the original save. All local coverage, Rust, native hosts, GLES, and both browser paths passed.
- Actual hosted Android API/ABI assembly verifies the application candidate before counting; physical phone testing not claimed.

## v0.175.0 candidate — native iOS home chest

- The expanded cottage's actual storage chest now opens the native SwiftUI material list with held/stored quantities and 100-item occupancy. Choose deposit/withdraw, review a bounded quantity, and explicitly transfer; Rust rejects changed or unavailable selections.
- Pure Swift model and actual stored-shell fixture verify real withdrawal, stale rejection, and exact restore. All local hosts, coverage, GLES, and both browser paths passed. Prior Android chest candidate passed exact hosted SDK assembly; hosted iPhoneOS ARM64 compilation verifies this candidate before tally.

## v0.176.0 — reviewed portable island backup core

- Read-only inspection validates a bounded portable snapshot independently of any live island and reports canonical size, gameplay day, coins, position, and pocket capacity. Restore requires the exact previously reviewed current snapshot, rejecting malformed candidates or stale baselines without changing the island.
- Genuine older saves migrate through the shared loader, and a successful restore clears transient gesture, input, and geometry state. Independent session, malformed/oversized input, stale baseline, exact restore, and geometry invalidation tests passed.
- Prior iOS chest candidate passed exact hosted native compilation; all local Rust, C/Swift/Kotlin, GLES, both browser paths, and seven coverage gates passed. No physical phone claim.

## v0.177.0 — bounded portable backup adapters

- Versioned C backup inspection and reviewed restore accept at most 8192 readable bytes per input, reject malformed UTF-8, preserve unchanged baseline on stale review, and retain no pointer.
- Native Swift/Kotlin/JNI host tests inspect the genuine older retained-shell snapshot, then move the current island and reject the stale baseline, confirm with the new exact baseline, and restore the previous bytes. C static/dynamic, Rust, all seven coverage gates, GLES, and both browser paths passed.

## v0.178.0 candidate — Android portable island documents and recovery

- Native Android adds explicit Backup export/import using the OS document picker, no broad storage permission. Reads are bounded to a 8,194-byte document envelope plus one sentinel byte; an optional final LF/CRLF is normalized to the canonical lowercase ASCII payload of at most 8,192 bytes, which remains the strict Bridge input.
- Review displays validated island details without mutating it. Explicit replacement revalidates the exact current baseline, atomically preserves the previous island first, verifies durable persistence, and retains an unreadable primary instead of overwriting it. The picker cancel path never writes a replacement.
- Kotlin host exercises bounded stream/hex normalization and a genuine saved-island review. All local Rust, C/Swift/Kotlin, GLES, coverage, and both browser paths passed. Actual hosted API37 Android compilation required before counting; no physical document-provider/device claim.

## v0.179.0 candidate — native iOS portable island documents and recovery

- SwiftUI exposes the user-selected Files importer/exporter, with a bounded document envelope and canonical hex payload. Review is read-only, cancellation does not write, and explicit replacement rechecks the exact current save, preserves an app-private previous-island recovery slot first, and verifies durable output.
- Pure Swift host checks actual fixture bytes, strict payload normalization, optional LF/CRLF, and oversize rejection. All local Rust, C/Swift/Kotlin, GLES, coverage gates, and both browser paths passed. Prior Android backup candidate passed actual hosted assembly; hosted iPhoneOS ARM64 compilation is required before counting this candidate. No physical Files/device claim.

## v0.180.0 — cross-client developed island document conformance

- A real developed original fixture has an expanded cottage, stored/retained shells, wardrobe, and an earned stamp. The web/desktop writer uses an optional terminal LF; mobile exports canonical no-LF ASCII. Document readers allow a 8,194-byte envelope for terminal LF/CRLF without increasing the 8,192-byte payload limit.
- Actual WASM export → desktop SaveSlot → Swift and Kotlin/JNI reviewed import/export → existing desktop and WASM restore passed. Canceled review and a stale baseline preserve current and durable scratch bytes. Phone outputs are byte-identical, and the desktop/web files differ only by LF. Browser E2E exercises no-LF/CRLF import, invalid/oversized file boundaries, cancellation, and explicit restore of the developed island.
- All seven coverage gates, exact C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per path passed. Prior iOS application compiled on the hosted Intel Mac; cross-client test is actual host interchange, not physical phone document-picker proof.

## v0.181.0 — reviewed native cottage layout wallpaper and wardrobe

- Native Rust cottage style inspection and stale confirmation guard. Real cottage and unlocked wallpaper/wardrobe fixtures validate changes; successful layout or wallpaper updates terrain, outfit updates actor only.
- All seven coverage gates, C/Swift/Kotlin/GLES host checks, 69 Node tests, and 129 browser tests at each route passed.

## v0.182.0 — bounded shared native cottage style adapters

- C ABI, JNI, Swift, and Kotlin expose reviewed cottage style and guarded change; actual fixture host tests check stale review, palette cycling, and bounded outputs.
- All seven coverage gates, C/Swift/Kotlin/GLES host checks, 69 Node tests, and 129 browser tests at each route passed.

## v0.183.0 — native Android cottage furniture wardrobe and wallpaper menu

- Android Home opens a cottage style selection indoors, and outside retains the improvements counter. The native model checks locked options, collision, and stale reviews. Actual Android SDK assembly required.
- All seven coverage gates, C/Swift/Kotlin/GLES host checks, 69 Node tests, and 129 browser tests at each route passed.

## v0.184.0 — native iOS cottage furniture wardrobe and wallpaper menu

- SwiftUI Home exposes original cottage layout, unlocked wallpaper, and wardrobe options inside the cottage, preserving outside improvements. Actual iOS SDK compilation required.
- All seven coverage gates, C/Swift/Kotlin/GLES host checks, 69 Node tests, and 129 browser tests at each route passed.

## v0.185.0 — release benchmark for reviewed native island actions

- Deterministic optimized C workloads review and reverse a chest transfer, reject stale backup restore, and measure selective wallpaper and outfit mesh changes.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.186.0 — headless native GLES completion benchmark

- Original GLES3 island and cottage scenes with pinned geometry, 32 warmups and 240 measured frames; separate CPU submission and glFinish completion, not display latency.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.187.0 — read-only enhanced native atlas projection

- Bounded north-up atlas with paths, planted trees, residents, furniture, lantern state, and outdoor anchor while indoors; preserves all legacy tile bits.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.188.0 — bounded native atlas C Swift and Kotlin bridge

- 1030-word bridge, exact legacy equivalence, short-buffer nonmutation, and real boardwalk snapshot host checks.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.189.0 — native Android interactive island atlas

- Read-only north-up cached map with landmarks, path/orchard counts, touch and directional inspection. Actual hosted Android SDK build required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.190.0 — native iOS interactive island atlas

- Read-only native SwiftUI canvas with real map, sector descriptions, landmark selection, and accessible directional controls. Actual hosted iOS SDK build required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.191.0 — read-only native field guide and specimen ledger

- Five original species/specimens, lifetime discoveries, pockets, storage, and permanent exhibition, with genuine save fixture read-only tests.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.192.0 — bounded C JNI Swift and Kotlin nature guide bridge

- 28 words with bounded outputs and verified lifetime and permanent exhibit data after actual saved island restore.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.193.0 — native Android field guide with habitats and exhibition progress

- Field guide from island journal with discovery/exhibit counts and exact pockets/chest/lifetime data for five original species/specimens. Native Android SDK build required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.194.0 — native iOS field guide with habitats and exhibition progress

- SwiftUI native island journal navigation to read-only field guide, original habitat hints, exact discovery/exhibit progress, and real stored inventory. Native iOS SDK build required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 69 Node tests, and 129 browser tests per route passed.

## v0.195.0 — persistent original woven rug and DW55 snapshot migration

- A real 80-coin purchase, three reviewed patterns, exact prior DW54 migration including 30-slot pockets, full canonical cross-client transfer and malformed/unpaid state rejection.
- Seven coverage gates, C/Swift/Kotlin/GLES, 70 Node tests, and 129 browser tests per route passed.

## v0.196.0 — browser cottage woven rug purchase and original pattern art

- Original tidegrass, sunset, and storm motifs, a visible counter item, and reviewed indoor pattern control. Browser playthrough verifies payment once, canvas redraw, and persistent selection.
- Seven coverage gates, C/Swift/Kotlin/GLES, 71 Node tests, and 130 browser tests per route passed.

## v0.197.0 — shared native cottage mesh for original woven rug

- The same original three palettes and geometric woven motif rendered into native terrain mesh with shallow depth separation, no collision change, and exact save restoration.
- Seven coverage gates, C/Swift/Kotlin/GLES, 71 Node tests, and 130 browser tests per route passed.

## v0.198.0 — desktop woven rug counter catalog and indoor control

- Shared catalog ID 7 costs 80 coins, raw-wgpu desktop counter and HUD expose the item, G changes the pattern indoors, and genuine inventory tests verify one charge.
- Seven coverage gates, C/Swift/Kotlin/GLES, 71 Node tests, and 130 browser tests per route passed.

## v0.199.0 — native reviewed rug style ABI and selective terrain refresh

- Separate scalar C/JNI/Swift adapter preserves existing v1 style ABI; outdoor purchase avoids any mesh update, stale and same-design changes are no-ops, and an actual design refreshes only cottage terrain.
- Seven coverage gates, C/Swift/Kotlin/GLES, 71 Node tests, and 130 browser tests per route passed.

## v0.200.0 — native Android woven rug purchasing and styling

- Android cottage counter and Home menu display the original woven rug and current design, with stale guard and actual hosted SDK assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 71 Node tests, and 130 browser tests per route passed.

## v0.201.0 — native iOS woven rug purchasing and styling

- SwiftUI cottage counter and Home menu display the same original rug, reviewed design, and correct coin price. Actual hosted iOS SDK compile required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 71 Node tests, and 130 browser tests per route passed.

## v0.202.0 — reviewed movable rug pose storage and DW56 migration

- Bounded tile anchoring, rotation, storage and centered default, no movement or currency changes, last door row reserved, and DW55 migrations preserve original ownership.
- Seven coverage gates, C/Swift/Kotlin/GLES, 72 Node tests, and 130 browser tests per route passed.

## v0.203.0 — browser rug arrangement preview and explicit apply

- Original floor preview with directional placement, rotation, stow, center, cancel, and explicit confirmation; rendered position and reload persistence verified.
- Seven coverage gates, C/Swift/Kotlin/GLES, 73 Node tests, and 131 browser tests per route passed.

## v0.204.0 — shared native floor rug relocation and rotation geometry

- Native shared terrain mesh matches browser footprint and orientation; stow restores unowned bare native floor, with exact persisted geometry.
- Seven coverage gates, C/Swift/Kotlin/GLES, 73 Node tests, and 131 browser tests per route passed.

## v0.205.0 — desktop rug arranging menu and shared candidate adjustment

- Raw-wgpu native floor-plan menu with keyboard/controller command navigation, review-only preview, stale rejection, rotary adjustment, stow, center, and selective rebuild; shared authoritative nudge calculation.
- Seven coverage gates, C/Swift/Kotlin/GLES, 73 Node tests, and 131 browser tests per route passed.

## v0.206.0 — native rug pose review and bounded platform adapters

- Seven-word read-only review with scalar candidate adjustment, preview and confirmation; short buffers rejected, both actual native host interfaces and terrain-only refresh.
- Seven coverage gates, C/Swift/Kotlin/GLES, 73 Node tests, and 131 browser tests per route passed.

## v0.207.0 — native Android reviewed rug placement interface

- Original native Home modal with directional movement, rotation, centering, stowing, floor preview and explicit Apply; actual hosted SDK assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 73 Node tests, and 131 browser tests per route passed.

## v0.208.0 — native iOS reviewed rug placement interface

- SwiftUI navigation from original Home style list into read-only preview, directional controls, rotate, center, stow and explicit apply; actual hosted iOS SDK required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 73 Node tests, and 131 browser tests per route passed.

- v0.208 hosted iOS follow-up: explicit typed intermediate values in rug pose adjustment resolve Swift SDK type-check timeout without changing the arithmetic. All local gates rerun; hosted iOS compilation required.

## v0.209.0 — original solid cedar side table purchase and collision-safe placement

- Real earned 120-coin purchase, one bounded solid footprint, door and fixed-furniture accessibility, exact stale review and movement collision, and DW57 migration preserving rug and pocket upgrades.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 131 browser tests per route passed.

## v0.210.0 — browser solid side table arrangement and original depth-ordered art

- Original cedar table, exact counter purchase, accessible floor tile selection, invalid doorway/furniture blocking, cancel/apply, stowing and reload.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 132 browser tests per route passed.

## v0.211.0 — shared native cedar side table geometry

- Original solid table with wood legs, slab, and runner; shared collision tile, exact geometry relocation and stow.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 132 browser tests per route passed.

## v0.212.0 — desktop side table improvement catalog and placement panel

- Original catalog item 8 for 120 coins, raw-wgpu K floor plan, shared reviewed selector and blocked-cell map, explicit apply and HUD.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 132 browser tests per route passed.

## v0.213.0 — bounded native side table validation mask and checked adapters

- Seven-word review with exact legal 64-bit tile mask, C/JNI/Swift reviewed confirmation, actual earned fixture, no outdoor mesh update, solid movement and terrain-only refresh.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 132 browser tests per route passed.

## v0.214.0 — native Android reviewed side table placement interface

- Home counter and arrangement dialog using authoritative valid-cell bitmask, stow and apply; actual hosted Android SDK required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 132 browser tests per route passed.

## v0.215.0 — native iOS reviewed side table placement interface

- SwiftUI Home navigation using native authoritative legal-cell mask, original price and explicit confirmation; actual hosted iOS SDK required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 74 Node tests, and 132 browser tests per route passed.

## v0.216.0 — preserve furnishing ownership across cottage expansion

- Actual expanded storage chest can occupy a previously valid side-table cell. Preserve legal positions, stow conflicting tables without refund or loss, and ensure all allowed layouts roundtrip.
- Browser explains automatic stowing; real earned 620-coin fixture verifies table purchase, expansion, reload, and repositioning.
- Seven coverage gates, C/Swift/Kotlin/GLES, 75 Node tests, and 133 browser tests per route passed.

## v0.217.0 — original two-tile window seat, collision-safe rotation, and DW58

- Real 160-coin purchase, horizontal or vertical solid two-cell footprint, resting interaction, independent original table placement, and combined reachability checks.
- Expansion preserves ownership and stows conflicting furniture; old DW57 islands migrate with an unowned seat.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, 133 browser tests per route, and exact native/web portable interchange passed.

## v0.218.0 — browser two-tile window seat purchase and reviewed rotation

- Buy once, review either orientation and two occupied cells, cancel or apply, stow, and restore. Original upholstered artwork and the actual shared seated anchor; no movement while editing.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

## v0.219.0 — shared native two-tile window seat geometry

- Original five-block cedar and upholstery mesh, exact anchor rotation and stow, same native actor pose at the actual seat; exact reconstructed room mesh after reload.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

## v0.220.0 — desktop window seat catalog and rotated floor plan

- Stable 160-coin catalog ID9; the raw-wgpu HUD shows both selected cells, legal anchors and explicit rotation, application, and stow. Read-only preview preserves earned funds.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

## v0.221.0 — bounded native window seat masks and checked placement

- Nine-word C/JNI/Swift bridge returns separate horizontal and vertical legal tile masks. Reviewed commit changes only terrain; seated pose changes only actor mesh. Native tests and exact earned fixture.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

## v0.222.0 — native Android window seat purchase and layout

- Original native purchase row and touch layout grid, two-cell selection, rotation/stow, explicit apply, and stale review checks. Actual hosted Android compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

## v0.223.0 — native iOS window seat purchase and layout

- SwiftUI original window seat purchase and sheet navigation, legal two-tile footprint, rotation, stow, and stale reviewed apply. Actual hosted iOS SDK compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

## v0.224.0 — bounded bitboard furniture reachability

- An 8-by-8 bitboard reconciles the fixed furniture, reserved doorway, connected walkable floor, and two-cell placement. Exhaustive all valid and invalid anchor, orientation, and layout cases match the previous queue-based reference.
- Reproducible optimized, uninstrumented benchmark at the same earned counter, with 128 reviewed placements per sample, 64 warmups, and 2,000 measurements.
- Seven coverage gates, C/Swift/Kotlin/GLES, 76 Node tests, and 134 browser tests per route passed.

Actual local benchmark receipts (nanoseconds per 128 placement reviews, p50/p99):
```
Before 16b06b511924ad70a3b65e667e9a6af391f0a301
rustc 1.100.1 (20ddd0171 2026-11-25)
9cf4fd41ece66ae0905cdada42db52b8f3d93a8eec1ee5e8f1d1e9a40358d9f4  crates/world/src/room.rs
mask checksum 232 p50 9750 ns p99 15709 ns
mask checksum 232 p50 9750 ns p99 16250 ns
mask checksum 232 p50 9708 ns p99 15959 ns
base commit 16b06b511924ad70a3b65e667e9a6af391f0a301 (rustc 1.100.1 (20ddd0171 2026-11-25))
b422eb58ef0d3c8363e3175a4736f8030cc3aa24d07968f7d706d2a09a851739  crates/world/src/room.rs
mask checksum 232 p50 1417 ns p99 1667 ns
mask checksum 232 p50 1375 ns p99 1666 ns
mask checksum 232 p50 1417 ns p99 1667 ns
```

## v0.225.0 — deterministic original weekly saltroot market quotes

- Sunday AM buy quote, twice-daily Mon–Sat resale, four deterministic original weekly patterns, closed hours, rollback handling, and read-only WASM bridge.
- Seven coverage gates, C/Swift/Kotlin/GLES, 77 Node tests, and 134 browser tests per route passed.

## v0.226.0 — reviewed saltroot transactions and DW59 ledger migration

- 20 basket weekly cap, earned coin purchase and resale, expiration, stale exact review, quantity and lifetime conservation checks, 38-byte portable ledger and old DW58 migration. Exact cross-client interchange.
- Seven coverage gates, C/Swift/Kotlin/GLES, 78 Node tests, and 134 browser tests per route passed.

## v0.227.0 — browser saltroot market and perishable inventory

- Visible crate count, Sunday/weekday rules, exact unit and total price, explicit quantity review and confirm, stale rejection, expiry, and reload. Actual earned browser end-to-end exercise.
- Seven coverage gates, C/Swift/Kotlin/GLES, 78 Node tests, and 135 browser tests per route passed.

## v0.228.0 — desktop raw-wgpu saltroot market review

- Native original HUD panel N, exact frozen quote, Tab refresh, quantity and explicit confirmation, stale review prevention and no geometry rebuild on market transaction.
- Seven coverage gates, C/Swift/Kotlin/GLES, 78 Node tests, and 135 browser tests per route passed.

## v0.229.0 — bounded native saltroot market review and exact trade

- Nine-word C ABI, JNI, and Swift bridge retains the exact 64-bit coin balance and stale review. Native buy changes no geometry and rejects duplicate or unavailable reviews.
- Seven coverage gates, C/Swift/Kotlin/GLES, 78 Node tests, and 135 browser tests per route passed.

## v0.230.0 — native Android saltroot market

- Original market button, native bounded quantity picker, exact price and total, explicit purchase/sale, and stale review rejection. Actual hosted Android SDK assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 78 Node tests, and 135 browser tests per route passed.

## v0.231.0 — native iOS saltroot market

- SwiftUI market sheet, immutable quote and bounded quantity stepper, explicit purchase/sale, safe no-trade and stale handling. Actual hosted iOS SDK compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 78 Node tests, and 135 browser tests per route passed.

## v0.232.0 — original dawnbell cultivars, hybrid propagation, and DW60

- Coral and cream primary seed strains; two watered neighboring strains propagate a violet or seaglass seed into an empty bed; water and bloom unlocks discovery. Sparse 42-byte color record with strict validation and DW59 migration. Exact cross-client interchange.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 135 browser tests per route passed.

## v0.233.0 — browser dawnbell seed selection and original colored flowers

- Visible seed picker, locked hybrid discovery, explicit reviewed planting, 2D and 3D original color palette; real browser seed/water/forward-day/hybrid unlock playthrough.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 136 browser tests per route passed.

## v0.234.0 — native shared cultivar color geometry

- Shared raw-wgpu, Metal and GLES scene data contains actual world cultivar; four original palettes, identical geometry bounds and exact scene bytes after restore.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 136 browser tests per route passed.

## v0.235.0 — desktop original seed selection menu

- Raw-wgpu L seed menu, authoritative discovery mask, explicit checked planting and terrain-only rebuild, no speculative mutation.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 136 browser tests per route passed.

## v0.236.0 — bounded native seed selection target review

- Five-word C/JNI/Swift review locks exact garden tile and discovery mask; rejects stale target or undiscovered cultivar, changes only terrain on successful planting.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 136 browser tests per route passed.

## v0.237.0 — native Android original garden seed menu

- Native seed selection and locked hybrid discovery; bounded exact target review, horizontal utility bar on narrow screens. Actual hosted Android SDK assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 136 browser tests per route passed.

## v0.238.0 — native iOS original garden seed menu

- SwiftUI seed selection and discovery with locked entries, exact tile review, horizontally scrolling utility bar. Actual hosted iOS SDK compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 79 Node tests, and 136 browser tests per route passed.

## v0.239.0 — reviewed browser garden seed target

- Browser uses the same frozen tile review as native clients; stale and locked choices cannot mutate the world.
- Seven coverage gates, C/Swift/Kotlin/GLES, 80 Node tests, and 136 browser tests per route passed.

## v0.240.0 — dawnbell discovery collection in the nature journal

- Original collection swatches, starter-versus-discovered seed status, and persistent hybrid unlocks in the nature journal.
- Seven coverage gates, C/Swift/Kotlin/GLES, 81 Node tests, and 137 browser tests per route passed.

## v0.241.0 — saltroot market lifetime activity record

- Read-only bought, sold, spent, received, and net coins; year rollover, precise Sunday reset, equal-price stale quote, and offline reload conservation.
- Seven coverage gates, C/Swift/Kotlin/GLES, 81 Node tests, and 137 browser tests per route passed.

## v0.242.0 — shared expanded cottage roof finish and DW61 migration

- Free reviewed cottage roof finishes unlock after paid expansion; exact DW60 migration, inventory, position, and currency conservation.
- Seven coverage gates, C/Swift/Kotlin/GLES, 82 Node tests, and 137 browser tests per route passed.

## v0.243.0 — browser cottage roof customization

- Original four roof finishes, review/cancel/apply, Canvas and WebGL palettes, and exact reload.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.244.0 — shared native original cottage roof palettes

- Native geometry preserves vertex positions and recolors only the original roof geometry.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.245.0 — desktop reviewed cottage roof menu

- H opens the expanded cottage roof menu; cursor preview, cancel, stale review, checked Apply, and static mesh rebuild.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.246.0 — cross-platform reviewed roof finish bridge

- Bounded C/JNI/Swift three-word review, checked application, exact portable state, and terrain-only refresh.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.247.0 — Android original roof finish review

- Native Android reviewed roof chooser, cancel and explicit Apply, with hosted SDK assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.248.0 — iOS original roof finish review

- Native SwiftUI picker and reviewed Apply, with hosted SDK compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.249.0 — shared daily island care board and DW62 migration

- Three fixed-per-day original daily activities, one 40-coin reward, tool-eligible bonus, validated ledger and exact DW61 migration.
- Seven coverage gates, C/Swift/Kotlin/GLES, 83 Node tests, and 138 browser tests per route passed.

## v0.250.0 — browser daily island care board with real action fixture

- Daily goals in nature journal, real tree shake, greeting, shell collection, reward and persisted 5 AM reset.
- Seven coverage gates, C/Swift/Kotlin/GLES, 84 Node tests, and 139 browser tests per route passed.

## v0.251.0 — raw-wgpu desktop daily care board

- F2 original care panel, frozen review day, explicit reward claim, and stale-day refresh.
- Seven coverage gates, C/Swift/Kotlin/GLES, 84 Node tests, and 139 browser tests per route passed.

## v0.252.0 — bounded daily care C JNI Swift review

- Eight-word review, real pickup fixture, one reward, stale day rejection, no terrain rebuild after claim.
- Seven coverage gates, C/Swift/Kotlin/GLES, 84 Node tests, and 139 browser tests per route passed.

## v0.253.0 — native Android daily care menu

- Original Android dialog with disabled claim until complete, reward receipt, and close; hosted SDK assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 84 Node tests, and 139 browser tests per route passed.

## v0.254.0 — native iOS daily care menu

- SwiftUI progress and reviewed reward, disabled incomplete claims, hosted SDK compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 84 Node tests, and 139 browser tests per route passed.

## v0.255.0 — live open daily care board rollover

- Update the open browser daily care panel exactly when a forward day is adopted; expired unclaimed reward remains unpaid.
- Seven coverage gates, C/Swift/Kotlin/GLES, 84 Node tests, and 140 browser tests per route passed.

## v0.256.0 — daily care status at a glance and quarter checkpoint

- Browser notes shortcut displays goal progress, ready, or claimed using a cached packed state updated on actual persistence events, not per-frame polling. Native desktop HUD uses the same care status and F2 shortcut.
- Seven coverage gates, C/Swift/Kotlin/GLES, 85 Node tests, and 140 browser tests per route passed.
- Exact portable interchange verified.

## v0.257.0 — original cedar fence kit and collision-safe island connectivity

- Eight reusable solid fence segments, 100 earned coins, checked rotation/lift/placement, path and door protection, no disconnection of currently reachable land, DW63 migration.
- Seven coverage gates, C/Swift/Kotlin/GLES, 85 Node tests, and 140 browser tests per route passed.

## v0.258.0 — browser cedar fence arrangement and original renderers

- Browser counter kit purchase, frozen direction preview, explicit Apply, lift to stock, Canvas and WebGL geometry, atlas marking, repeat purchase and reload proof.
- Seven coverage gates, C/Swift/Kotlin/GLES, 86 Node tests, and 142 browser tests per route passed.

## v0.259.0 — shared native fence rotation and atlas detail

- Native geometry follows both original rail directions; exact restore and lift; browser map orientation and WebGL mesh test.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.260.0 — native desktop fence catalog and frozen panel

- F3 review with cached placement result, explicit apply, stock recovery, original catalog item in all native menus. Hosted Android assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.261.0 — bounded reviewed native fence bridge

- Seven-word C/JNI/Swift review with one connectivity check per new target, actual portable fixture, checked direction and terrain refresh.
- Fixed fence-before-invitation save roundtrip: Mira skips a fenced south approach; both invitation/fence orderings verified.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.262.0 — Android cedar fence review controls

- Native radio choice and reviewed Apply, invalid option disabled, original stock and feedback. Hosted Android assembly required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.263.0 — iOS cedar fence review controls

- Native SwiftUI direction picker and reviewed Apply, invalid options disabled; simpler typed utility labels. Hosted iOS compilation required.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.264.0 — constant-time derived fence lookup

- Packed two-bit derived cache rebuilds only after checked placement, lifting, or restore; canonical save stays unchanged. Exhaustive tile/orientation comparison to the linear reference.
- Uninstrumented release benchmark measured a fully developed 1,024-cell scan with 0, 4, and 8 fences and reviewed placement, using identical checksums and paired runs.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.265.0 — original seasonal copperwake fish and DW64 ledger

- Summer dawn species with fixed cast-time identity, separate pockets, release, sale, unique exhibit, chest, milestones, and validated DW63 migration.
- Seven coverage gates, C/Swift/Kotlin/GLES, 87 Node tests, and 142 browser tests per route passed.

## v0.266.0 — browser seasonal copperwake fishing and exhibit

- Original copper-toned fish art, summer dawn catch, release, field guide, separate sale/collection, and exact reload.
- Seven coverage gates, C/Swift/Kotlin/GLES, 88 Node tests, and 144 browser tests per route passed.

## v0.267.0 — desktop copperwake inventory trade exhibit and chest

- Native pocket release at shore, 11-kind trade, sixth exhibit, 12-kind chest, plus actual browser deposit/withdraw/reload proof.
- Seven coverage gates, C/Swift/Kotlin/GLES, 88 Node tests, and 145 browser tests per route passed.

## v0.268.0 — Copperwake portable mobile inventory bridge

- Added reviewed sale, exhibit donation, and release in shared mobile dispatch, with versioned 26-word chest review. Legacy 24-word storage callers keep their exact field offsets.
- Rust tests, bounded C ABI, Swift and Kotlin host tests exercise actual Copperwake caught-fish fixtures, stale reviewed quantities, and old/new layouts.

## v0.269.0 — Android Copperwake menus

- Copperwake appears in Android reviewed trade, donation, and chest menus, with a named catch and explicit shore release action.
- Kotlin JNI host checks exercise actual catch fixtures, stale sale quotes, chest review, and the named release result.

## v0.270.0 — iOS Copperwake menus

- Native SwiftUI pocket, trade, donated specimen, and home chest interfaces expose the original Copperwake species with catch and release feedback.
- Swift host checks use actual season-caught portable fixtures and old/new ABI compatibility; actual iOS SDK compilation required before counting.

## v0.271.0 — shared mobile nature journal review

- Added allocation-free bounded 20-word collection review with six lifetime discovery counts, retained pocket and chest counts, and the exhibit mask.
- Read-only C/JNI/Swift bridge tested actual Copperwake fixture before and after donation and stored fish. Old save format and geometry remain unchanged.

## v0.272.0 — Android nature journal and cabinet

- Native journal shows discovery, held and stored counts, and six independently donated exhibits. Open from Nature utility or by facing the collection cabinet.
- Kotlin JNI host checks read-only review, one donated specimen while discovery remains, and unsigned lifetime counts. Actual hosted Android SDK required.

## v0.273.0 — iOS nature journal and cabinet

- Dedicated native SwiftUI nature journal, accessible from the utility row or cabinet, with distinct discovered, held, stored, and exhibited specimens.
- Swift host verifies real caught-fish and donated-specimen fixtures; actual hosted iOS SDK compilation required before counting.

## v0.274.0 — clone-free specimen donation preview

- Shared authoritative read-only review preserves precedence for all six original specimen kinds and the checked commit operations. Mobile and desktop no longer clone an entire world for each preview.
- Current and migrated fixture states run equivalent review/commit checks and identical canonical save checksums. Paired optimized Rust CPU measurements are recorded in benchmarks.md.

## v0.275.0 — combined furnishing restore and reachable seat approaches

- Validate the completed combined furniture snapshot, not an invalid intermediate load. New placements, rearrangements, and stows require connected floor and at least one cardinal seat approach; old valid combined states can be recovered without losing ownership. Actual cardinal movement reaches the freed seat.

## v0.276.0 — browser enclosed seat regression

- Actual browser purchase, rotate, blocked enclosing table, safe table placement, and exact reload exercise the newly reviewed floor rules.

## v0.277.0 — legacy room recovery across browser and native geometry

- Actual old engine-created corner placement loads intact. Browser guides moving/stowing the table first; desktop plan and mobile masks confirm blocked moves are read-only and keep geometry unchanged.

## v0.278.0 — Android authoritative stow readiness and live Apply state

- Android uses the authoritative stow preview, with live Apply enablement and guidance to move another furnishing first. Kotlin host verifies an actual legacy save and recovery.

## v0.279.0 — iOS authoritative stow readiness and recovery guidance

- SwiftUI uses the same checked stow readiness, labels blocked stows, and preserves the recovery path. Swift host tests the actual legacy fixture.

## v0.280.0 — bounded daily local postcard archive and DW65 migration

- One original postcard per forward adopted island day, seven-entry newest-first archive, persistent read state, exact reviewed identity, and strict canonical save validation. Older DW64 data migrates with an empty mailbox, while existing wildlife and other progress are preserved.

## v0.281.0 — shared original neighbor postcard catalog

- Twelve original postcards are authored once in Rust and exposed as bounded text bytes and sender IDs for every client. Catalog uniqueness, text bounds, and exact byte tests.

## v0.282.0 — browser native island mail and dawn refresh

- Original postcard card layout, unread indicator, archive, explicit read, forward-day refresh, pause/focus/modal handling, and real browser save/reload proof.

## v0.283.0 — desktop original island mail controls

- F4 opens the native raw-wgpu mailbox; arrows select reviewed identities, Tab refreshes, Enter marks read without rebuilding geometry. Shared catalog text wraps to bounded lines, with mailbox HUD count.

## v0.284.0 — bounded mobile postcard review and shared text bridge

- Eighteen-word C/JNI/Swift review, checked read action, bounded exact original ASCII text, and genuine WASM-authored mailbox fixture. C static/dynamic, Swift, and Kotlin verify no mutation on review, unchanged geometry, and exact persistent read state.

## v0.285.0 — Android original island mailbox

- Native scrollable postcard archive at the cottage counter, shared authored text, dates, unread badges, explicit read, and immediate local save. Modal input stays neutral; the HUD refreshes the unread count only at clock or read updates.
- Kotlin JNI host checked the real mailbox fixture before and after reading. Actual Android SDK compilation required before counting.

## v0.286.0 — iOS original island mailbox

- Native SwiftUI mail archive, shared original postcards, checked date/kind read, immediate save, and cached unread HUD. Swift host verified the genuine mailbox fixture and preserved letter text after marking read.
- Actual hosted iOS SDK compilation required before counting.

## v0.287.0 — original browser cottage postbox artwork

- Original wall-mounted mailbox with muted teal body, cap, brass plaque, and dark letter slot in Canvas and WebGL. Actual WebGL test verifies all four parts and no geometry changes on reading.

## v0.288.0 — shared native cottage-mounted postbox geometry

- Four original facade boxes in native raw-wgpu/Metal/GLES shared geometry, no extra collision, unchanged terrain geometry after reading and restore. Native scene, mobile, and real GLES host checked.

## v0.289.0 — authoritative seasonal wildlife window mask

- Shared cast-time fish selection, adopted-day moth season, and bounded six-specimen schedule. All months and hours, forward dawn, and backwards civil clock verified, with no save changes.

## v0.290.0 — browser live wildlife calendar

- Original field-guide labels come directly from Rust; journal shows open and closed windows, preserving hidden art and unidentified species names. Real browser dawn, day, and evening/month transitions checked.

## v0.291.0 — desktop live field-guide schedule

- Native journal selection displays shared time and season window, open/closed status, and reminder that a catch is not guaranteed. Read-only tests and same save bytes.

## v0.292.0 — mobile shared field-guide schedule and text bridge

- Native bounded C/JNI/Swift shared schedule mask follows each session clock and static ASCII field labels. Read-only state and output buffer safety verified.

## v0.293.0 — Android nature journal seasonal windows

- Native nature journal displays shared time/season window and current open state, with live clock refresh before review. Kotlin actual summer boundary checked.

## v0.294.0 — iOS live nature journal seasonal windows

- SwiftUI nature journal displays authoritative shared windows and refreshes while open on island clock changes. Swift host verifies summer dawn-to-day boundary.

## v0.295.0 — civil weather interval rollover

- Gregorian leap and year rollover, midnight cutover, and representable calendar end tested.

## v0.296.0 — deterministic two-interval weather outlook

- Read-only shared forecast uses the same authoritative seeded weather function; exact future climate tests and bounded WASM words.

## v0.297.0 — web island weather outlook

- Accessible expandable island notes show the next two periods with cached refresh, seed replacement invalidation, and actual midnight transition browser test.

## v0.298.0 — native desktop weather outlook

- F6 read-only raw-wgpu text panel uses exact shared future conditions; menu ownership and mesh checks preserve the world.

## v0.299.0 — shared mobile weather outlook ABI

- Six bounded words across C, JNI, and Swift, preserving canonical island state; invalid and unavailable slots and midnight tested.

## v0.300.0 — Android nature journal island outlook

- Original native nature journal shows the shared weather forecast at open; actual Kotlin host validates midnight labels.

## v0.301.0 — iOS live nature journal island outlook

- SwiftUI nature journal displays upcoming periods and refreshes with the native island clock; Swift host verifies two exact labels.

## v0.302.0 — original daily neighbor conversation catalog

- Thirty-six unique original weather and time-aware neighbor lines, three variants driven by the adopted civil gameplay day. No save mutation.

## v0.303.0 — bounded shared conversation exports

- WASM exposes the exact conversation code and immutable original ASCII text with explicit invalid and end-of-text sentinels.

## v0.304.0 — web daily neighbor banter

- Web conversation uses the shared catalog; actual browser verifies repeated greeting, forward day variation, and reload stability.

## v0.305.0 — raw-wgpu native conversation text

- Native desktop removed duplicate text and wraps shared original dialogue at a bounded width, preserving the gift and errand menu behavior.

## v0.306.0 — mobile shared original conversation bridge

- Add bounded C/JNI/Swift dialogue text and session conversation code without breaking existing review fields, tested with portable fixtures.

## v0.307.0 — Android original neighbor conversations

- Android conversation panel reads the shared reviewed code and original text from Rust, with no separate content table.

## v0.308.0 — iOS original neighbor conversations

- SwiftUI neighbor panel now uses the shared original text catalog. Exact Swift host test preserves reviewed gifts and errands.

## v0.309.0 — clone-free neighbor gift reviews

- Read-only exact gift review uses the same authoritative preconditions as delivery. Three paired optimized Rust benchmarks measure native menu review costs, with equal results and canonical snapshots.

## v0.310.0 — original Saturday Tideglass Trail calendar

- Four original shore stations lie on the fixed sand ring. Local Saturday 05:00-22:00, adopted day, and exact standing position are verified.

## v0.311.0 — persistent weekly trail and seasonal keepsakes

- Checked station, once-per-event stamps, four original seasonal keepsakes, and no coin or pocket reward. DW66 migrates existing mail and other progress, with strict invalid-ledger checks.

## v0.312.0 — bounded shared trail WASM review

- Five authoritative review words, four exact station tiles and names, and checked stamp action. No UI-owned progression.

## v0.313.0 — browser Tideglass Trail journal

- Original weekly trail journal and keepsake album use actual movement and reviewed stamps. Browser verifies final station, offline reload, and fresh following Saturday.

## v0.314.0 — original shore inlay art in both browser renderers

- Eight flat teal and brass inlays per station drawn in Canvas and WebGL, no collision or stamp-time mesh change.

## v0.315.0 — native static Tideglass trail inlays

- Shared native scene mesh renders the identical original non-solid four shore markers; exact save/stamp terrain invariant and GLES shader test.

## v0.316.0 — native desktop Tideglass trail review

- F7 raw-wgpu trail panel shows current station and four keepsakes. Enter stamps checked review, Tab refreshes. No geometry rebuild on stamp.

## v0.317.0 — bounded mobile Tideglass trail bridge

- Five-word C/JNI/Swift authoritative review; bounded station name/coordinate and reviewed stamp. Genuine WASM route fixture verifies native completion and no geometry rebuild.

## v0.318.0 — Android native Tideglass Trail journal

- Native Android modal shows four shores and seasonal keepsakes, reviewed stamp with immediate save. Kotlin host completes genuine shared WASM route fixture.

## v0.319.0 — iOS native Tideglass Trail journal

- SwiftUI original weekly trail panel displays current station and seasonal keepsakes. Reviewed stamp saves immediately, refreshes at civil minute; Swift host verifies shared route.

## v0.320.0 — original cottage seasonal keepsake display

- Shared original four tideglass colors. Earned badges add a non-solid wall-mounted shadowbox in the browser cottage, with locked slots and expansion-relative placement.

## v0.321.0 — native cottage keepsake gallery geometry

- Original native wall-mounted shadowbox uses shared Rust palette, exact earned badge bits, and no floor collision. Save reload and GLES rendering checked.

## v0.322.0 — offline visible keepsake gallery gameplay proof

- Genuine WASM route earns a keepsake, enters the cottage, and verifies exact rendered color pixels in memory before and after offline reload.

## v0.323.0 — original explorer appearance catalog

- Five skin tones, five hair colors, three eye colors, and four hairstyles: 300 validated original combinations.

## v0.324.0 — portable reviewed explorer appearance

- Free appearance changes at home, with stale/invalid review protection. DW67 stores two bytes and migrates earlier saves with unchanged trail, mail, and inventory.

## v0.325.0 — bounded appearance WASM review and color catalog

- Shared Rust names, palette, and checked appearance changes exposed through bounded words and byte APIs.

## v0.326.0 — original explorer appearance in both browser renderers

- Canvas and WebGL share Rust palette and four original silhouettes. Cached actor geometry changes without reuploading terrain.

## v0.327.0 — browser reviewed explorer appearance editor

- Original accessible preview, 300 cosmetic combinations, cancel without mutation, apply with one actor upload, and persistent reload verified in the real browser.

## v0.328.0 — native original explorer palette and silhouettes

- Shared Rust native avatar includes appearance in mesh cache identity, tested across all tools and seated poses without terrain mutation.

## v0.329.0 — native desktop appearance editing

- F9 raw-wgpu appearance panel reviews and cycles four cosmetic fields, applies only checked changes, and preserves the island on cancel.

## v0.330.0 — shared mobile appearance review

- Rust C ABI, JNI, and Swift bridge validate the same appearance catalog; portable saves and actor-only refresh are tested using a migrated cottage fixture.

## v0.331.0 — Android explorer appearance menu

- Native Looks menu reviews all four fields, supports cancel, and commits a checked, free, saved appearance change.

## v0.332.0 — iOS explorer appearance menu

- Native SwiftUI Looks menu presents the shared option names and palette swatches, with checked apply, cancel, and save.

## v0.333.0 — original island flourishing review

- Five equally weighted scores reflect flourishing gardens, placed paths and furnishings, neighbor relationships, exhibits, and care. Real portable fossil donation increases the score without any new save fields.

## v0.334.0 — shared WASM island review snapshot

- One bounded read-only snapshot and original catalog; genuine WASM donation and portable reload reproduce the score.

## v0.335.0 — browser flourishing journal

- Accessible progress meters and actionable tips reflect a genuine donation, preserve the save on review, and survive offline reload.

## v0.336.0 — native desktop island flourishing panel

- F10 renders the shared score and original guidance with raw wgpu; Tab refresh, close, and no geometry or save mutation.

## v0.337.0 — bounded native island review bridge

- One eight-word C/JNI/Swift review, original shared title and suggestion catalog, and genuine fossil donation test with actor and terrain unchanged during review.

## v0.338.0 — Android island flourishing guide

- Native Island utility shows all five scores and actionable hints without modifying the world.

## v0.339.0 — iOS island flourishing guide

- Native SwiftUI Island utility shows all five scores, progress bars, and original guidance without modifying the world.

## v0.340.0 — clone-free shared cottage shop review

- One immutable reviewed mutation plan replaces all eleven full-island clones. Paired uninstrumented measurements and all 33 commit digests match.

## v0.341.0 — original stone and wood neighbor errands

- Once the relevant tools are owned, Mira has new stone and wood requests on four recurring monthly days. DW68 preserves existing saves and conserves distinct material delivery ledgers. All clients label the actual requested item.

## v0.342.0 — reviewed material errand delivery

- Shared Rust reviews the exact day, status, and kind; stale or duplicate commands are rejected. Genuine engine-produced fixtures prove stone and wood deliveries, payment, native labels, save reload, and offline browser behavior.

## v0.343.0 — native material errand immediate persistence

- Native Android and iOS save successful errand and gift transactions immediately. Kotlin/Swift hosts verify both real material fixtures, stale commands, exact coin receipts, reload, and no geometry rebuilding.

## v0.344.0 — live daily neighbor conversation expiry

- The open browser conversation automatically invalidates yesterday’s accepted delivery and gift buttons at the 05:00 island-day boundary. The real stone request expires with no coins paid, and the next greeting offers the correct new request.

## v0.345.0 — original Northlight pier infrastructure

- Two permanent plank deck tiles extend the northern shore into fishable water. Paid construction uses earned coins; distinct land collision, original shared mesh/map and DW69 save migration preserve prior progress.

## v0.346.0 — browser Northlight pier construction and fishing

- Build the pier once at the cottage counter, update one static render and atlas, walk out to the deck and cast into sea; exact offline save reload preserves money and position.
- Preserve the day’s fossil excavation provenance across same-hole sunpear planting and transplantation, rejecting impossible base sites without allowing a repeat fossil.

## v0.347.0 — native Northlight pier improvement catalog

- Shared reviewed catalog, desktop shop, Android and iOS all use the same earned 240-coin price. Native bridge verifies exactly one terrain update and preserves the purchased portable save.

## v0.348.0 — original monthly Northlight Catch Day

- Third Sunday 08:00–17:00, three retained pier catches, one reviewed 120-coin reward, four seasonal pennants, and a strict DW70 lifetime ledger. No retroactive or duplicate reward.

## v0.349.0 — browser Northlight Catch Day event

- Nature journal and notes shortcut expose the original schedule, real three-fish progress, seasonal pennants, and checked claim. Actual browser fishing and offline reward reload verified.

## v0.350.0 — native desktop Northlight Catch Day panel

- F11 raw-wgpu panel reviews the actual ready event, stale-day rejection, refresh, and one claim without rebuilding terrain.

## v0.351.0 — bounded mobile Catch Day review and claim

- Six stable C/JNI/Swift review words and checked claim. Real WASM-generated pier fixture verifies exact 460 coins, stale review, no geometry rebuild, and portable reload.

## v0.352.0 — Android Northlight Catch Day guide

- Native Catch Day utility displays real progress, four pennants and one reviewed reward, with immediate save and refreshed menu.

## v0.353.0 — iOS Northlight Catch Day guide

- Native SwiftUI Catch Day utility displays real progress, seasonal pennants, explicit checked claim, immediate save, and civil-clock updates.

## v0.354.0 — original earned fishing pennant cottage gallery

- Earned original seasonal fabric pennants hang above the cottage window in the shared native mesh and browser Canvas. Shared palette and earned bits, no floor collision or save mutation.

## v0.355.0 — responsive cottage wall framing and pennant visual proof

- Fit the entire cottage back wall in the Canvas at wide and narrow sizes. A real earned pennant is visible after walking home, after an offline reload, and on a narrow touch viewport; in-memory pixel verification retains no images.

## v0.356.0 — read-only original island event planner

- Shared Rust planner computes the next or current Tideglass Trail and Northlight Catch Day using the authoritative Gregorian calendar, event windows, adopted island date, and pier prerequisite. Handles clock rollback, leap and century boundaries, and year 9999; no save mutation.

## v0.357.0 — browser upcoming island events calendar

- Local event calendar in island notes shows scheduled dates, precise opening and closing times, active windows, and the pier requirement. Actual WASM and browser coverage include day adoption, event boundaries, and offline reload.

## v0.358.0 — desktop island outlook with upcoming events

- F6 now shows weather and the two shared original event dates, opening hours, current active state, and pier requirement. Raw-wgpu text panel, no mutation.

## v0.359.0 — bounded C ABI and native event calendar bridge

- Ten-word native session observation, explicit unavailable slots, capacity and handle checks, untouched sentinel, canonical save preservation, C/JNI/Swift host coverage.

## v0.360.0 — Android nature journal upcoming island events

- Kotlin nature journal displays upcoming island dates, time windows, and pier prerequisite using the authoritative session snapshot.

## v0.361.0 — iOS nature journal upcoming island events

- SwiftUI nature journal displays the same original event dates, windows, and pier prerequisite, with checked native model and host tests.

## v0.362.0 — five additional lifetime island stamps

- Added daily care, Tideglass seasons, Northlight Catch Day, pier construction, and fish variety milestones. Fifteen entries and the two 16-bit protocol lanes preserve native signed sentinels. DW71 same-size migration honors all old claims, rejects forged new bits in legacy saves and unearned claims, and preserves canonical cross-client snapshots. All journal clients show the new catalog.

## v0.363.0 — exact new lifetime stamps across clients

- Genuine catch-day fixture earns the pier and event stamps once, verifies both state identities, and reopens canonical progress offline in the browser and native hosts.
- A regression test earns exactly 320 shell coins, funds the pier, catches three event fish, claims 120 coins, buys the 200-coin bench, and reloads the zero-balance save. Validated event earnings are decoded before dependent purchase checks.

## v0.364.0 — clone-free shared home chest review

- Review plans copy only the bounded pocket record and one chest count, replacing whole-island copies in desktop/iOS/Android previews. Recalculate on commit; preserve every result and snapshot. Paired uninstrumented native benchmarks cover 390 reviewed and committed cases across three genuine fixtures.

Exact serial A/B results (nanoseconds per 130-review batch):

```text
pair 1
shell_chest p50_ns=36408 p99_ns=37770 checksum=15433728
fish_chest p50_ns=36486 p99_ns=38196 checksum=15040512
outdoor p50_ns=36888 p99_ns=38486 checksum=8519680
shell_chest p50_ns=575 p99_ns=750 checksum=15433728
fish_chest p50_ns=567 p99_ns=712 checksum=15040512
outdoor p50_ns=268 p99_ns=378 checksum=8519680
pair 2
shell_chest p50_ns=38016 p99_ns=39020 checksum=15433728
fish_chest p50_ns=38076 p99_ns=39277 checksum=15040512
outdoor p50_ns=38045 p99_ns=39100 checksum=8519680
shell_chest p50_ns=592 p99_ns=792 checksum=15433728
fish_chest p50_ns=585 p99_ns=747 checksum=15040512
outdoor p50_ns=269 p99_ns=324 checksum=8519680
pair 3
shell_chest p50_ns=39209 p99_ns=40259 checksum=15433728
fish_chest p50_ns=38192 p99_ns=40031 checksum=15040512
outdoor p50_ns=37791 p99_ns=39684 checksum=8519680
shell_chest p50_ns=567 p99_ns=654 checksum=15433728
fish_chest p50_ns=562 p99_ns=664 checksum=15040512
outdoor p50_ns=256 p99_ns=308 checksum=8519680

```

## v0.365.0 — seasonal fishing rewards enrich island flourishing

- Each distinct original seasonal fishing pennant contributes two care points, capped at twenty for the measure. The original daily care, trail, and errand routes remain valid; repeat claims do not earn duplicate score. No save change. Updated guidance and actual WASM proof.

## v0.366.0 — earned home chest expansion and DW72 migration

- Three genuinely earned island stamps enlarge a cottage chest from 100 to 200 items after cottage expansion. Bounded immutable review and exact ledger conservation. DW72 appends one versioned flag; legacy saves retain 100 capacity and all records. Native desktop shop and chest review use live capacity. Redemption is local and fictional, duplicate redemptions reject.

## v0.367.0 — browser home chest expansion and live capacity

- Cottage counter redemption uses three genuine earned stamps, rejects duplicate redemption, shows live capacity, and persists over 100 real shells across offline reload. WASM bounded read-only transfer review and capacity.

## v0.368.0 — coherent native expanded chest review bridge

- Add a versioned 27-word ABI preserving v2 fields and appending authoritative capacity. Bounded native C/JNI/Swift calls and actual browser-authored 120-shell expanded-chest fixture verify exact conservation and stale reviewed transfer rejection.

## v0.369.0 — Android expanded chest and redemption controls

- Native Kotlin improvements list and chest quantity dialogs use actual capacity and stamp pricing. Genuine browser-authored expanded-chest fixture and native extraction checked.

## v0.370.0 — iOS expanded chest and redemption controls

- SwiftUI improvements list and chest quantities use exact capacity from bounded native review, with original stamp pricing and genuine stored items verified through Swift host.

## v0.371.0 — original sea-glass chest upgrade artwork

- Earned larger chest uses an original sea-glass cedar and brass palette in browser and shared native room. No change to footprint or vertex count, real pixel proof and offline restore.

## v0.372.0 — bounded exact maximum chest transfer

- Shared storage planner finds the exact largest valid transfer in at most eight immutable previews. Real fixture exhaustive checks cover every quantity in both directions, invalid items, partial stacks, full pockets and chest. Add WASM query and unchanged canonical snapshot proof.

## v0.373.0 — browser reviewed chest maximum actions

- Each material receives explicit Store maximum and Take maximum buttons, based on the shared bounded planner. Invalid/stale counts refresh without transferring; actual 120-shell single-click movement and offline reload verified.

## v0.374.0 — raw-wgpu home chest maximum selection

- Native chest shows engine-calculated maximum for selected direction. Space selects the amount without changing the world, Enter performs checked transfer. Real 120-item fixture and preserved zero maximum.

## v0.375.0 — coherent native maximum transfer review

- Bounded v4 51-word storage observation preserves v3 fields and includes all twelve deposit and withdrawal maxima from one shared session. Capacity checks and actual 120-shell transfer prove native C/JNI/Swift parity.

## v0.376.0 — Android reviewed maximum chest selection

- Android quantity dialogs display exact engine maximum for both directions, provide Select maximum without committing, and reject unavailable directions. Kotlin host verifies actual large chest model.

## v0.377.0 — iOS reviewed maximum chest selection

- SwiftUI transfer stepper and maximum selection use the shared coherent review, hold a separate Transfer button, and exclude impossible directions. Verified actual large chest Swift model.

## v0.378.0 — original sunpear snack and grown orchard relocation

- Eating retained sunpears grants up to three persistent original landscaping charges; an adult planted tree can be transplanted only when fully rested, consuming exactly one. New fruit ledger conserves sales, gifts, planting, storage, snacks, and charges; mature potted trees regrow naturally after relocation. DW73 compatible ledger migration.

## v0.379.0 — browser sunpear snack and mature-tree relocation

- Browser pockets explicitly offer eating a sunpear, live landscaping charges and mature-tree labeling. Real fruit growth, consumption, shovel lift, offline restore and replanted mature tree with three-day cooldown checked using actual WASM.

## v0.380.0 — native pocket snack and mature-tree feedback

- Original native desktop pocket modal offers a separate explicit snack action, live landscaping charges, and adult-tree labels; planting remains a separate action. Actual WASM-grown fruit fixture verifies consumption, stale selection refusal, mature lift, portable restore, and replant.

## v0.381.0 — portable checked snack review

- One bounded 34-word coherent review gives native clients actual pocket slots, fruit count, landscaping charges, and potted growth. A separate reviewed eat operation rejects stale quantity, slot, and charge state without changing planting. Rust, C, Kotlin, and Swift host checks verify actual retained fruit and conservation.

## v0.382.0 — Android snack and mature-tree inventory menu

- Android review uses one coherent native snapshot; distinct plant and eat choices, explicit charge count, stale selection feedback, and adult-tree label. Pure native host tests exercise selection labels, cap hiding, and malformed-review refusal.

## v0.383.0 — iOS snack and mature-tree inventory menu

- SwiftUI pockets use the same bounded review with explicit eat and plant choices. Native feedback distinguishes mature lift, snack prerequisite, and cooldown. Swift host tests exercise menu review, cap hiding, and malformed-review refusal.

## v0.384.0 — reviewed direct tool choice

- Shared bounded tool-choice mask and review distinguish hands from landscaping, refuse unavailable or stale choices, preserve active cast or aim on unchanged selection, and cancel held actions only on real switches. Rust/WASM tests exercise every tool and indoor refusal.

## v0.385.0 — browser tool ring

- Original six-choice keyboard, touch, and controller tool palette uses reviewed shared state, accessible focus, locked tools, fresh inputs, and no movement while open. New browser test exercises actual crafted net and D-pad selection.

## v0.386.0 — raw-wgpu native tool palette

- Desktop Tab or D-pad down opens a raw-wgpu tool selection panel, showing owned tools, active selection, and locked tools. Menu applies only reviewed choice, rejects stale state, and shares existing focus-neutral controls.

## v0.387.0 — portable checked tool ring bridge

- C, JNI, and Swift native clients receive one four-word reviewed tool palette snapshot. Shared selection rejects stale or unavailable tools, preserves a same-tool net hold, and invalidates genuinely switched gestures. Bounded native host review and selection verified.

## v0.388.0 — Android original tool-ring menu

- Native Android shows owned, locked, and equipped tools in an explicit palette. Separate touch and fresh D-pad down shortcuts open the paused modal; the reviewed choice is sent to the Rust session.

## v0.389.0 — iOS original tool-ring menu

- Native iOS uses the same reviewed tool palette, with SwiftUI sheet, explicit locked choices, fresh D-pad down, and focus-loss cancellation. Host verification checks actual availability and selected tool semantics.

## v0.390.0 — friendship portrait rewards

- Two original portrait rewards derive from twelve independent monotonic friendship points. Actual daily greetings, repeated-greeting refusal, persistence, and bounded shared colors verified; no new save fields.

## v0.391.0 — friendship portrait journal and dialogue

- Browser journal and resident conversation surface the actual friendship reward progress. Real twelfth greeting earns Mira's portrait without granting Alder's, and offline reload preserves progress.

## v0.392.0 — native original cottage friendship portraits

- Shared native geometry draws earned original resident portraits on the back wall, separate from windows and other keepsakes. Genuine world fixture shows exact post-greeting geometry and unchanged floor collision and portable restore.

## v0.393.0 — browser cottage friendship portrait art

- Original geometric frames display earned portraits with matching native wall anchors and shared palette. Bounded palette unit test and in-memory rendered pixel proof persist offline.

## v0.394.0 — native friendship portrait journal

- Raw-wgpu resident and journal panels show independent derived portrait progress, including earned state after actual greeting and reload. Existing milestone selection and donation controls stay unchanged.

## v0.395.0 — portable friendship portrait review

- Five-word bounded C/JNI/Swift review exposes derived mask, threshold, and two independent saved friendship totals. Actual eleven-to-twelve-point greeting and invalid/short handle cases verified.
