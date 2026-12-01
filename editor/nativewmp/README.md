# Native editor WMP records — development only

Not a playable release. Do not include in the launcher update channel.

This module reads and writes native .objects, .header and .kingdominfo members. Place requires an engine-generated complete record of the exact nation and class, not a proxy. The active engine catalog must supply definitions. TestNativeSlavicRecords uses synthetic payloads and checks IDs 149 and 148, nation 4, coordinates, unchanged original records, rejection of duplicate IDs, truncated records and unsupported nations. Local Go test passed; no actual WMP archive/game/Windows validation.

Remaining: export engine catalog and exact record templates, safe HPFS archive growth/writing, references and terrain bounds validation, integrate original editor UI and graphics (32-bit ABI limited to three nations), Windows round-trip testing, launcher integration. No gameplay or production manifest changes.

Sources: release/test20-4-editor: fixes/test20.1/src/world.rs (MissionWorld::read_original, class::stored_base), editor-release/Edytor/source/wmp.go, editor-release/Edytor/Mods/Slowianie/mod.json. Original binaries not distributed.

Target: editor is part of OpenTzar Core, same active mod registry as game, existing Launcher Map Editor button, no separate panel or channel.
