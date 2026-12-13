"""Install TEST03 after late.py. No simulation state survives either search."""
from pathlib import Path
import sys
src=Path(sys.argv[1])/'src'
def edit(path,*pairs):
    p=src/path
    s=p.read_text(encoding='utf-8')
    for old,new in pairs:
        assert s.count(old)==1,old
        s=s.replace(old,new)
    p.write_text(s,encoding='utf-8')

edit('gameplay/ai/navy.rs',('''        let fits = |w: &World, probe: &mut MapObject, p: [i32; 2]| {''','''        // The coast walk does not mutate the map. Only the probe moves.
        // Match placement(..., None, true) without rebuilding occupied and
        // bridge grids at each of up to four corners per candidate.
        let mut blocked = None;
        let mut fits = |w: &World, probe: &mut MapObject, p: [i32; 2]| {'''),
('''            p[0] >= 0 && p[1] >= 0 && site_test(w.sim, w.m, w.g, w.lib, probe)''','''            if p[0] < 0 || p[1] < 0 {
                return false;
            }
            if probe.class != class::HARBOR {
                return site_test(w.sim, w.m, w.g, w.lib, probe);
            }
            let mask = blocked.get_or_insert_with(|| occupied(w.g, w.m, w.lib, None, true));
            let ok = harbor_site(w.g, mask, w.lib, probe);
            #[cfg(test)]
            assert_eq!(ok, site_test(w.sim, w.m, w.g, w.lib, probe));
            ok'''))

edit('gameplay/movement.rs',('''/// What does not move: the terrain and the objects that stand still, kept''','''/// Scoped to one fish turn. Moving a patch only changes STATIC in its
/// old and new footprints. Rebuild before reading any possibly stale
/// cell, including cells shared by multiple objects. No bits are cleared
/// manually. The cache is never used for pathfinding or movement of units.
#[derive(Default)]
pub(super) struct FishGrid {
    snapshot: Option<Cells>,
    changed: Vec<[i32; 4]>,
}

impl FishGrid {
    pub(super) fn read(&mut self, to: [u16; 2], size: [usize; 2],
                       fresh: impl FnOnce() -> Cells) -> &Cells {
        let [x, y] = at(to);
        let area = [x, y, x + size[0] as i32 - 1, y + size[1] as i32 - 1];
        if self.changed.iter().any(|&r| overlap(area, r)) {
            self.snapshot = None;
            self.changed.clear();
        }
        self.snapshot.get_or_insert_with(fresh)
    }

    pub(super) fn moved(&mut self, old: [i32; 4], new: [i32; 4]) {
        self.changed.extend([old, new]);
    }
}

/// What does not move: the terrain and the objects that stand still, kept'''))

edit('gameplay.rs',('    for (place, j) in patches.into_iter().enumerate() {','''    let mut grid = movement::FishGrid::default();
    for (place, j) in patches.into_iter().enumerate() {'''),
('''        let cells = movement::cells_now(sim, m, g, lib);
        let free = movement::block(to, picture)''','''        let size = footprint(lib, o);
        let area = [size[0].max(picture[0]), size[1].max(picture[1])];
        let cells = grid.read(to, area, || movement::cells_now(sim, m, g, lib));
        #[cfg(test)]
        {
            let full = movement::cells_now(sim, m, g, lib);
            for p in movement::block(to, area).filter(|&p| cells.inside(p)) {
                assert_eq!(cells.at(p), full.at(p));
            }
        }
        let free = movement::block(to, picture)'''),
('''        if free && clear {
            position(&mut m.objects[j], to);''','''        if free && clear {
            position(&mut m.objects[j], to);
            grid.moved(own, movement::footprint_rect(lib, &m.objects[j]));'''))

with (src/'gameplay/formation_drill_tests.rs').open('a', encoding='utf-8') as f:
    f.write("""
#[test]
fn turbo_fish_overlap_map_edge_and_held_patch_match_full_build() {
    let (_, lib) = bare();
    let mut m = turbo_world(64, 5);
    let g = MapGrid { name: String::new(), side: 64, cells: vec![0; 4096] };
    for (o, pos) in m.objects.iter_mut().zip([[5,5],[5,5],[6,6],[63,63],[4,4]]) {
        o.class = class::FISHPATCH;
        position(o, pos);
    }
    m.objects[4].flags |= FLAG_HELD;
    let sim = Simulation::new(&m, &lib, 64, "grass");
    let mut grid = movement::FishGrid::default();
    grid.read([5,5], [2,2], || movement::cells_now(&sim, &m, &g, &lib));
    for (k, to, query) in [(0,[6,5],[7,4]),(1,[5,6],[4,4]),(4,[8,7],[8,7]),
                            (3,[62,62],[63,63]),(2,[8,8],[6,6]),(1,[63,63],[62,62])] {
        let old = movement::footprint_rect(&lib, &m.objects[k]);
        position(&mut m.objects[k], to);
        grid.moved(old, movement::footprint_rect(&lib, &m.objects[k]));
        grid.read([32,32], [2,2], || panic!("disjoint query must reuse snapshot"));
        let mut rebuilt = false;
        let cells = grid.read(query, [2,2], || {
            rebuilt = true;
            movement::cells_now(&sim, &m, &g, &lib)
        });
        assert!(rebuilt);
        assert_eq!(cells.word, movement::cells_now(&sim, &m, &g, &lib).word);
    }
}
""")

# A flood reads the world, but cannot place anything until it returns.
# Reuse a fresh cells_now, not the older movement snapshot used for spacing.
edit('gameplay.rs',('''    let cells = movement::cells_now(sim, m, g, lib);
    if matches!(o.class, class::GATE_WOOD | class::GATE_STONE) {
        return gate_site(&cells, m, lib, o);''','''    let cells = movement::cells_now(sim, m, g, lib);
    land_site_on(sim, m, lib, o, &cells)
}

fn land_site_on(sim: &Simulation, m: &MissionWorld, lib: &ObjectLibrary,
                o: &MapObject, cells: &pathing::Cells) -> bool {
    if matches!(o.class, class::GATE_WOOD | class::GATE_STONE) {
        return gate_site(cells, m, lib, o);'''),
('site_cell(&cells, lib, o, [x, y], &land_unit)','site_cell(cells, lib, o, [x, y], &land_unit)'))

edit('gameplay/ai/build.rs',(
'        let out = flood.run(budget, |p, stop| self.test(w, s, start, p, stop));',
'''        let mut current = None;
        let out = flood.run(budget, |p, stop| self.test(w, s, start, p, stop, &mut current));'''),
('''        stop: &mut bool,
    ) -> bool {
        let rect''','''        stop: &mut bool,
        current: &mut Option<Cells>,
    ) -> bool {
        let rect'''),
('''            *stop = site_test(w.sim, w.m, w.g, w.lib, &probe);''','''            *stop = if probe.class == class::HARBOR {
                site_test(w.sim, w.m, w.g, w.lib, &probe)
            } else {
                let grid = current.get_or_insert_with(|| movement::cells_now(w.sim, w.m, w.g, w.lib));
                land_site_on(w.sim, w.m, w.lib, &probe, grid)
            };
            #[cfg(test)]
            assert_eq!(*stop, site_test(w.sim, w.m, w.g, w.lib, &probe));'''),
('    let apart: Vec<usize> = apart.map_or(Vec::new(), |l| l.to_vec());','    let apart = apart.unwrap_or_default();'),
('    for j in apart {','    for &j in apart {'),
('''    for sy in (sector[1] - 2).max(0)..n.min(sector[1] + 3) {
        for sx in (sector[0] - 2).max(0)..n.min(sector[0] + 3) {
            if !sector_safe(w, p, [sx, sy], rect) {
                return false;
            }
        }
    }
    true
}
/// 0x411dd0: no fighter, nor finished tower, of a kingdom not allied in
/// the sector has the rect within its sight (+0x6a).
fn sector_safe(w: &World, p: &Player, s: [i32; 2], rect: [i32; 4]) -> bool {
    for (j, o) in w.m.objects.iter().enumerate() {
        if !alive(o) || w.sim.gameplay.actors[j].sector != Some([s[0] as u16, s[1] as u16]) {''',
'''    // This is a pure existence check. Scan once for the exact union
    // of the same (up to 25) sectors, using the actor's recorded sector.
    let xs = (sector[0] - 2).max(0)..n.min(sector[0] + 3);
    let ys = (sector[1] - 2).max(0)..n.min(sector[1] + 3);
    for (j, o) in w.m.objects.iter().enumerate() {
        if !alive(o) || !w.sim.gameplay.actors[j].sector.is_some_and(|[x, y]|
            xs.contains(&(x as i32)) && ys.contains(&(y as i32))) {'''))
