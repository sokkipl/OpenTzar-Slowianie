# Native editor stage 7 — 2026-12-01

## User-confirmed baseline
A/B in-game counts verified by user; C/D and E/F received positive general user feedback. Individual object behaviors and complete native payloads are not verified.

## Private diagnostic G
Based on E (all tiles 0x0090, flat land). Nine records, nation 4: upgraded tower class 39, stone wall class 61 with masks 0/16/24, upgraded gate class 68 stored base 67 with orientations 0/1/2/3, harbor class 54. Walls/gates have 64-byte diagnostic records; other records 56 bytes. HP 50, zeroed unverified class tails; not production templates. The map is 60,928 bytes, .objects is 641 bytes, all 14 other named members byte-identical to E. Structural re-read verified class codes, stored classes, IDs, count and nation. Harbor is land-based only for artwork diagnostic; valid coast/shipyard behavior requires an authentic coastal WMP. No private maps committed.

## Rust engine bridge
- SceneSession accepts a native WMP plus its unstarted MissionWorld and MapGrid, checks class, nation, owner, ID and coordinate identity in native record order, allows only trailing synthesized sound objects, and projects move history onto a cloned engine mission.
- render uses ObjectLibrary::build (existing graphics, player masks, anchors and sprite selection).
- editor_can_move exposes the existing private placement query with the moved object's index ignored and its actual building/unit footprint. Does not change game behavior or start simulation.
- Save-as uses the previously implemented no-clobber verified publication.
- Engine-side script-policy callback is mandatory; caller must use the matching map terrain and loaded assets. Walls, gates, bridges and other complex object movement remain excluded. No graphical event handlers or native UI yet.
- Added identity regression test and development-only pull_request CI trigger. Rust compiler not present in the local environment, actual engine build and tests pending. No merges or production updates.

Next: in-game G check, verify real coast and complete class templates, confirm Rust CI, and wire scene into native map editor UI. General mod registry is still not implemented.
