# Native editor stage 3 — 2026-11-30

Development only. No public game/launcher channel updates. No original Tzar assets are included in these changes.

## Verified locally
- Go prototype: five tests passed with OT_WMP_AUDIT_DIR set, including the new checked append-only edit transaction and fixture export; go vet passed.
- Python auditor: four unit tests passed.
- Independent Python auditor successfully opened both generated HPFS/WMP files and confirmed 19 appended objects (20 total), the explicitly requested player 1 nation change to 4, preservation of prior object records, unchanged terrain/triggers, and correct header count.
- New Go source/test blob hashes match the tested local files. All fixtures are synthetic, not authentic game maps.

## Rust engine integration (source committed; compilation and tests not yet verified)
- world/editor_catalog.rs: engine class table, stored base, class categories, nation selection based on current game switch; preview constructor uses the actual starting::new_object function, with explicit caller-supplied availability.
- world/editor_catalog/records.rs: lossless native member decoder/encoder, class validation, checked placement from same-class complete native templates, nation record editing.
- world/editor_catalog/hpfs.rs: append-only HPFS writer and named-member verification.
- world/editor_catalog/draft.rs: in-memory transaction connecting both modules.
- CI configured to require all four Rust editor tests and independently cross-audit Go-generated fixtures on Linux and Windows.
- No local Rust compiler was available. Do not treat source or configured workflows as successful build results.

## Remaining production gates
1. Real WMP from a legally owned installation: validate the independent readers and writer against it, then load the result via MissionWorld::read_original and MapGrid; original Tzar editor may have its own additional allocator requirements.
2. HPFS old pages remain unreachable; unknown allocator metadata and compatibility with other readers are not established. No on-disk write from the Rust draft API yet.
3. Runtime preview objects are not proven to contain complete native WMP payloads. Validate native templates, references, terrain footprints, ownership, orientation, neutral objects, map bounds, and script semantics. No invented health/flags or proxy classes.
4. Current game itself still implements fixed nation IDs and static class table. Implement authoritative active nation/class registry from shared mod definitions before exposing a palette; the current selectable_nations and preview APIs do not automatically register new nations.
5. Native UI (or faithful original editor UI), terrain tools, object move/remove, undo, campaign/script editing, native render integration, safe disk save and launcher integration remain to be implemented and regression tested.
