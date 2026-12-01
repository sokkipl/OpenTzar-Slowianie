# Native editor stage 1 — 2026-11-30

Development only, based on c12a19b13d7113a65622573716a201842dbfd85a. No changes to the launcher, game runtime, public channel or the original Tzar installation.

## Implemented
- Preserved Astra's records.go and tests verbatim from dev/native-map-editor, without importing unrelated launcher changes.
- hpfs.go: validated member reader, append-only replacement with direct/indirect page allocation and updated page count; rereads and compares every named file before returning the result. Input bytes unchanged. No disk writes.
- Tests: synthetic archive growth across the 126 direct-pointer boundary, truncated/missing member rejection, empty replacement, native record round trip with 20 objects including class 149 and 148 and nation 4.
- Local Linux amd64 Go 1.23.2: all three tests passed; go vet passed. Git blob hashes of all source/test files and go.mod match the repository. CI configured for Windows and Linux; Windows result not verified.

## Important limitations / next gates
1. The HPFS allocation layout is inferred from the existing TEST20.4 reader. Old data pages become unreachable, and any unknown allocator/free-space metadata is not interpreted. Do not distribute rewritten maps before verifying against an actual legally supplied WMP and the independent Rust reader. Synthetic fixture is not proof of compatibility.
2. Obtain a real small WMP fixture from a legally owned installation or user-created map; do not commit proprietary assets. Validate byte-for-byte unchanged named members and open through the real engine.
3. Export the active engine catalog (class, stored_base, nation, graphics, category) and complete engine-backed object templates. Do not invent payload flags, HP or references. Validate map bounds, object identifiers, script/objext references and ownership. No sidecar or proxy objects.
4. Port the verified logic into OpenTzar Core Rust; do not ship this isolated Go prototype as the final editor. Use atomic save to a new file, then verified replace if needed.
5. Native UI integration or faithful reimplementation of original editor; use actual mod assets and shared game registry; test original maps and all four nations. Publish only after Windows round-trip and regression tests pass. No changes to gameplay or update channels in this branch.
