# OpenTzar – Smart Pathfinding

Experimental engine feature, all factions and mods. Do not merge or publish a release until integration tests pass. Preserve original installation, stats, combat ranges, economy and unrelated changes.

## Movement
- Inspect existing movement, pathing, combat, Group and GroupPath implementations before modifying them. Reuse existing path search rather than assuming it needs replacement.
- Shared route corridor per group, stable slot assignment, local collision avoidance within bounded distance of corridor. Predict friendly collisions approximately 3–5 cells ahead, tune by speed and footprint. At narrow passages temporarily form a column and reassemble on exit. Deterministic yielding and reservations prevent deadlocks; bounded replanning budget and cooldown; no teleportation or passing through occupied cells.
- Preserve individual movement speed stats; in coherent formation optionally pace to slowest member without changing stats. Avoid indefinite waiting for unreachable members. STOP cancels group, temporary and original orders.

## Combat formations
- Initial options: line, two ranks, column, wedge, defensive square, loose formation. Proposed defaults: two ranks for mixed groups; melee in front, ranged/support behind, cavalry on flanks where terrain permits. Player-selected formation overrides automatic layout. Slot assignment stable and footprint-aware, rotate with group heading using hysteresis; do not allow excessive lateral detours.
- Formation is a movement objective, not rigid collision geometry. Temporarily relax during combat, keep rear ranks in valid attack range and avoid blocking front ranks. Restore formation after combat only if compatible with current order. Hold-position units never abandon their assigned position to regroup.
- UI placement and keybindings to be determined after inspecting existing controls; do not overwrite existing shortcuts.

## Attack orders
- Explicit target remains primary. If reachable and attackable using existing combat rules, attack it. Otherwise engage a hostile unit directly blocking the forward attack corridor, rather than routing the whole army around the enemy front. Store temporary target separately. Reevaluate when blocker moves/dies, resume primary target when reachable; avoid oscillation using hysteresis. Do not attack unrelated enemies or structures on a plain move order; respect existing stance and visibility rules. Attackable blocking walls may be engaged under explicit attack orders. No targeting hidden enemies through fog. Ranged units use existing valid range and line-of-fire rules; no new range bonuses or damage modifiers.

## Acceptance tests
1. Single unit navigates U-shaped obstacle and avoids corner clipping.
2. Opposing friendly groups pass a narrow corridor without endless replanning.
3. 50 mixed units pass a building and regroup; formation slots do not oscillate.
4. Selected rear enemy behind a shield line: melee engages blockers, then resumes original target; ranged attacks original target when valid.
5. STOP and redirect cancel temporary attacks and regrouping; save/load preserves relevant order state with compatibility.
6. Unreachable target stops safely; boats, flying units and workers retain existing behavior.
7. 500 vs 500 benchmark against baseline: measure tick time, path queries, stuck units, and deterministic replay if supported. No release without regression tests.

## Implementation status
Specification only. Full movement/pathing/combat sources must be obtained from the current source archive before implementation. The current public tree exposes fixes/test20.1/src/gameplay.rs, which imports those modules, but not their individual source files. No runtime change or build is claimed.
