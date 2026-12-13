"""Install after fish.py. No persistent index, saved state or modified orders."""
from pathlib import Path
import sys
src=Path(sys.argv[1])/'src/gameplay'
def once(s,old,new):
    assert s.count(old)==1,old
    return s.replace(old,new)

p=src/'combat.rs'
s=p.read_text(encoding="utf-8")
a=s.index('fn candidates(')
b=s.index('/// The best of',a)
original=s[a:b]
# A single AI decision reads a single unchanged world. Reuse the ordered
# target list for all threatened places, preserving overlaps and tie order.
s=s[:a]+'''#[cfg(test)]
'''+original.replace('fn candidates(', 'fn reference_candidates(')+original+s[b:]
a=s.index('fn candidates(')
b=s.index('/// The best of',a)
body=s[a:b]
body=once(body,'''            if x.x as i32 > area[2]
                || x.y as i32 > area[3]
                || t == u''','''            let (px, py) = (x.x as i32, x.y as i32);
            // Reject distant units before reading simulation state. Buildings
            // can have arbitrary modded sizes, so always use their actual rect.
            if px > area[2] || py > area[3]
                || (!x.building() && (px + 1 < area[0] || py + 1 < area[1]))
                || t == u''')
body=once(body,'    order\n}', '''    #[cfg(test)]
    assert_eq!(order, reference_candidates(sim, m, lib, c, u, area));
    order
}''')
s=s[:a]+body+s[b:]
a=s.index('    if threatened {',s.index('fn search_computer('))
b=s.index('            match (best, found)',a)
s=s[:a]+'''    if threatened {
        let mut areas = Vec::new();
        for &slot in &places {
            let Some((rect, r)) = record(slot) else {
                continue;
            };
            if !threat(r) {
                continue;
            }
            let s = rect.map(|v| v.div_euclid(8));
            areas.push([s[0] * 8, s[1] * 8, s[2] * 8 + 7, s[3] * 8 + 7]);
        }
        let bounds = areas.iter().copied().reduce(|a, b| [
            a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3]),
        ]);
        if let Some(bounds) = bounds {
            let nearby = candidates(sim, m, lib, c, u, bounds);
            // Filtering a stable sort preserves the original sector tie order.
            // Do not collapse duplicate or overlapping places.
            for cells_in_place in areas {
                let mut found = None;
                for &t in &nearby {
                    let r = cells(lib, &m.objects[t]);
                    if r[0] <= cells_in_place[2] && r[1] <= cells_in_place[3]
                        && r[2] >= cells_in_place[0] && r[3] >= cells_in_place[1]
                        && better(sim, m, lib, c, &hooks, u, found, t)
                    {
                        found = Some(t);
                    }
                }
                #[cfg(test)]
                assert_eq!(found, best_in(sim, m, lib, c, &hooks, u, cells_in_place));
'''+s[b:]
s=once(s,'    } else if look {','        }\n    } else if look {')
p.write_text(s,encoding='utf-8')

p=src/'movement.rs'
s=p.read_text(encoding='utf-8')
s=once(s,'''    cleared: &dyn Fn(&Cells, [i32; 2]) -> bool,
) {
    let layer = lib.layer(o);''','''    cleared: &dyn Fn(&Cells, [i32; 2]) -> bool,
    layer: usize,
) {
    #[cfg(test)]
    assert_eq!(layer, lib.layer(o));''')
s=once(s,'mark_mover(&mut cells, sim, lib, k, o, t, &|_, _| false);','mark_mover(&mut cells, sim, lib, k, o, t, &|_, _| false, lib.layer(o));')
s=once(s,'    let mut marked = Vec::with_capacity(movers.len());','''    // ObjectLibrary::layer depends only on class in this immutable
    // library. Keep the table local to this one walk, even across mod swaps.
    let mut layers = [u8::MAX; crate::world::CLASSES.len()];
    let mut marked = Vec::with_capacity(movers.len());''')
s=once(s,'        mark_mover(&mut cells, sim, lib, k, o, t, &cleared);','''        let layer = &mut layers[o.class];
        if *layer == u8::MAX {
            *layer = lib.layer(o) as u8;
        }
        mark_mover(&mut cells, sim, lib, k, o, t, &cleared, *layer as usize);''')
p.write_text(s,encoding='utf-8')

with (src/'formation_drill_tests.rs').open('a', encoding='utf-8') as f:
    f.write("""
#[test]
fn turbo_target_prefilter_covers_all_unit_sizes() {
    for class in 0..crate::world::CLASSES.len() {
        let o = MapObject { class, ..Default::default() };
        if crate::selection::unit(&o) && !o.building() {
            let (_,lib) = bare();
            assert!(footprint(&lib,&o).into_iter().all(|n| n <= 2));
        }
    }
}
""")
