# Native editor stage 5 — 2026-12-01

## User-confirmed baseline
Private maps A and B loaded in OpenTzar with one Slavic peasant and nine European peasants, respectively. See STAGE4.md. This confirms these specific map files work, not general original editor compatibility.

## Private diagnostic maps C and D
Based on the user-tested B map, retaining its exact archive length (59,904 bytes), terrain, scripts, IDs, positions and object count. Only the object member and player 1 nation byte were changed. Both maps passed local structural re-read and exact comparison of all other named member data.
- C: native class IDs 149–157, nation 4, nine military/scout objects.
- D: native class IDs 1, 148, 145, 146, 147, 144, 17, 18, 157, nation 4.
- These are intentionally diagnostic records: the 56-byte payloads reuse the previously tested peasant layout, including HP 50, rather than engine-validated class-specific payloads. Class code and stored class are the actual engine IDs; no sidecar or runtime substitution is involved. DO NOT use as production templates or evaluate balance from these maps.
- Test class recognition, artwork, selection and motion. Actual in-game results pending. Neither private file is committed to GitHub.

## Save-as safety
- Go save.go: temporary file in destination directory, sync, re-read byte equality, caller-provided validation, no-clobber publication via hard link, temporary cleanup.
- Go save_test.go: local Linux test and go vet passed; committed blob hashes matched local tested sources.
- Rust world/editor_catalog/save.rs implements equivalent guard and HPFS-based synthetic regression test; compilation pending. CI now explicitly requires that test.
- Filesystems without hard-link support fail safely rather than replace any existing file. Directory crash durability and production engine verifier integration are not established.

No launcher, public update manifest, original installation or gameplay changes. Next: verify Slavic class diagnostic maps, obtain complete engine-backed templates and validate class-specific parameters before making a placeable palette; native UI and general mod registration remain unfinished.

## User feedback — 2026-12-01
After receiving diagnostic maps C and D, the user reported `działa` (works). Record this as positive in-game feedback on the diagnostic stage; individual class rendering, movement, selection, HP and separate map-by-map results were not enumerated. Production template validation and Rust compilation remain open.
