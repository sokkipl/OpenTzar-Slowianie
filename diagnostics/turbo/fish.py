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

anchor='fn build(sim: &Simulation, m: &MissionWorld, g: &MapGrid, lib: &ObjectLibrary) -> Cells {'
edit('gameplay/movement.rs',(anchor,anchor+'''
    build_map(sim, m, g, lib, true)
}

/// Fish add only STATIC. First draw everything else, so overlapping
/// patches and underlying structures can be restored exactly on departure.
fn build_map(sim: &Simulation, m: &MissionWorld, g: &MapGrid, lib: &ObjectLibrary, fish: bool) -> Cells {'''),
('''        if !on_map(sim, k, o) {
            continue;
        }
        if mobile(o) {''','''        if (!fish && o.class == class::FISHPATCH) || !on_map(sim, k, o) {
            continue;
        }
        if mobile(o) {'''),
('''/// What does not move: the terrain and the objects that stand still, kept''','''/// One fish turn only. Count overlapping patches plus one permanent
/// reference where the original terrain or a structure already sets STATIC.
pub(super) struct FishGrid {
    pub(super) cells: Cells,
    counts: BTreeMap<[i32; 2], usize>,
}
impl FishGrid {
    pub(super) fn new(sim: &Simulation, m: &MissionWorld, g: &MapGrid, lib: &ObjectLibrary) -> Self {
        let mut grid = Self {
            cells: build_map(sim, m, g, lib, false),
            counts: BTreeMap::new(),
        };
        for (k, o) in m.objects.iter().enumerate() {
            if o.class == class::FISHPATCH && on_map(sim, k, o) {
                grid.mark([o.x, o.y], footprint(lib, o), true);
            }
        }
        grid
    }

    fn mark(&mut self, pos: [u16; 2], size: [usize; 2], add: bool) {
        for p in block(pos, size) {
            if !self.cells.inside(p) {
                continue;
            }
            let base = usize::from(self.cells.at(p) & STATIC != 0);
            let n = self.counts.entry(p).or_insert(base);
            if add { *n += 1; } else { *n -= 1; }
            self.cells.set(p, STATIC, *n != 0);
        }
    }

    pub(super) fn relocate(&mut self, sim: &Simulation, k: usize, o: &MapObject,
                           lib: &ObjectLibrary, to: [u16; 2]) {
        if on_map(sim, k, o) {
            let size = footprint(lib, o);
            self.mark([o.x, o.y], size, false);
            self.mark(to, size, true);
        }
    }
}

/// What does not move: the terrain and the objects that stand still, kept'''))
edit('gameplay.rs',('    for (place, j) in patches.into_iter().enumerate() {','''    let mut snapshot = None;
    for (place, j) in patches.into_iter().enumerate() {'''),
('''        let cells = movement::cells_now(sim, m, g, lib);
        let free = movement::block(to, picture)''','''        let grid = snapshot.get_or_insert_with(|| movement::FishGrid::new(sim, m, g, lib));
        let cells = &grid.cells;
        #[cfg(test)]
        assert!(cells.word == movement::cells_now(sim, m, g, lib).word);
        let free = movement::block(to, picture)'''),
('''        if free && clear {
            position(&mut m.objects[j], to);''','''        if free && clear {
            grid.relocate(sim, j, o, lib, to);
            position(&mut m.objects[j], to);'''))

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
    let mut grid = movement::FishGrid::new(&sim, &m, &g, &lib);
    for (k, to) in [(0,[6,5]),(1,[5,6]),(4,[8,7]),(3,[62,62]),(2,[8,8]),(1,[63,63])] {
        assert_eq!(grid.cells.word, movement::cells_now(&sim, &m, &g, &lib).word);
        grid.relocate(&sim, k, &m.objects[k], &lib, to);
        position(&mut m.objects[k], to);
    }
    assert_eq!(grid.cells.word, movement::cells_now(&sim, &m, &g, &lib).word);
}
""")
