# Native editor stage 4 — real WMP fixture, 2026-11-30

The user provided a genuine editor-created WMP for private testing. The original and modified maps are not committed or redistributed through GitHub.

## Observations
- HPFS, 512-byte pages, 111 pages (56,832 bytes), root inode 1.
- 15 named file members under MAPS; 128×128 tiles, 32,768 bytes; 1 object record (class 1, code 0x20000, marker 0, payload length 56, owner 1, nation 1, ID 1).
- Kingdom member has 8 records of 152 bytes; player 1 and 2 active.
- Header contains additional nonzero fields at offsets 12, 16, 20, 24 and 28. Page 110 is not reached through the named member tree; its meaning is unverified. Some inodes have additional pointer/unused bytes. Do not infer free-list/allocator semantics.
- The input was successfully parsed using two separately implemented local Python readers following the established layout.

## Two private test copies
A: change only the nation byte of player 1 and the existing shared-class peasant to nation 4. Exactly 2 changed bytes, same 56,832-byte length, all other named member data unchanged. This tests the shared class's civilization handling, not a new Slavic-only class.
B: append 8 copies of the authentic same-class European peasant record, IDs 2–9, different adjacent coordinates on identical terrain. Original record unchanged; object count 9, member 65 to 585 bytes (crosses page boundary). Prototype append-only algorithm produced 59,904 bytes. All named members except objects and header were byte-identical.
Both copies were re-read and verified by a second Python parser. Neither was opened in the actual game or original editor; Windows verification pending.

## Code improvements
Go and Rust experimental archive writers now preserve the existing inode/page layout and unknown allocation metadata for equal-size replacements, and skip byte-identical replacements. Regression tests added. This reduces unnecessary archive growth. The committed changes still need CI compilation and tests; the private map copies were produced and verified locally using Python, not the updated Rust binaries.
For size-changing writes, append-only allocation still does not update unknown allocator metadata; do not save over a user's original map or distribute as production-ready. Validate actual game loading, then investigate native allocation metadata and safe original-editor interoperability.

## User acceptance check — 2026-12-01
The user reports that the two private test maps loaded with the expected nine peasants and one Slavic peasant respectively. This confirms the tested maps load in OpenTzar. No independent screenshot or runtime log was provided. This does not yet verify a Slavic-only class, original editor interoperability, arbitrary maps, or the compiled Rust writer.
