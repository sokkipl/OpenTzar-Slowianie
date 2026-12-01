# Native editor DEV02 — constructor-backed insertion groundwork

Based on DEV01 commit 0394a397f1f9a875ba43d8669c677fe80d582254, isolated so DEV01 CI is not cancelled.

## Changes
- templates.rs uses the runtime constructor starting::new_object to generate object fields from the actual loaded attribute catalog. Rejects absent attribute rows, missing image definitions, disabled nations, inactive kingdoms, and unsupported layouts. The caller must supply authoritative class/nation availability; the editor does not yet have a general dynamic mod registry.
- Candidate layout is limited to 17 ordinary classes (peasant, seven common buildings and nine Slavic military/scout classes). Some may be unavailable if their actual asset table lacks an attribute row. Excludes ships, special geometry, animals, mage/priest and other complex state. Marker and class code are experimental; no claim that all generated records are authentic original editor templates.
- SceneSession::candidate_placement checks terrain/occupancy through the gameplay placement function, writes a candidate native WMP in memory, then independently reopens via Container, MapGrid and MissionWorld::read_original and compares terrain, object IDs, classes, owner, civilization, coordinates, health and payload. The current session and original file remain unchanged. Rejects scripted/campaign maps and maps with sounds.
- Synthetic unit test checks constructor payload serialization, class mapping and inconsistent fields. Neither this test nor DEV02 compilation has been executed yet. No frontend controls connected to insertion; acceptance into session history (including undo/redo of insertions), deletion, full palette, terrain editing and mod registry remain to implement.

## Verification
Previous stage-7 CI run 46557758497 succeeded on Windows and Linux including Rust editor tests. DEV01 run 46566968758 was still running when this branch was created. DEV02 branch does not trigger that workflow automatically. Do not merge until DEV01 binary is verified, then compile DEV02 and test real assets, placement, save/load and history.

No public launcher channel, original Tzar installation, private WMP or assets changed.

## DEV01 acceptance — 2026-12-01
GitHub Actions run 46566968758 completed successfully, including compilation, tests, Windows packaging and artifact upload (15449663430). The user reports `dizała` after receiving DEV01. Record positive in-game/editor feedback; individual movement, undo/redo and save/reload steps were not separately enumerated. DEV02 is still unverified.
