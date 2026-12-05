//! Point orders for groups of single-cell ground units.
use super::pathing::{BRIDGE, Cells, GATEWAY, OCCUPIED, TRANSIT, WALL};
use super::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap};

fn adjacent(p: [i32; 2], d: [i32; 2]) -> [i32; 2] {
    [p[0] + d[0], p[1] + d[1]]
}
const DIRECTIONS: [[i32; 2]; 8] = [
    [1, 0],
    [0, 1],
    [-1, 0],
    [0, -1],
    [1, 1],
    [-1, 1],
    [-1, -1],
    [1, -1],
];
fn distance(a: [i32; 2], b: [i32; 2]) -> u32 {
    let x = a[0].abs_diff(b[0]);
    let y = a[1].abs_diff(b[1]);
    10 * x.max(y) + 4 * x.min(y)
}
pub(super) fn step_clear(cells: &Cells, p: [i32; 2], q: [i32; 2]) -> bool {
    cells.inside(q)
        && cells.passable(q)
        && (p[0] == q[0]
            || p[1] == q[1]
            || (cells.passable([p[0], q[1]]) && cells.passable([q[0], p[1]])))
}

// A penalty, not a ban: routes through narrow gates and bridges still work.
const WALL_COST: u32 = 6;
const OBSTACLE_COST: u32 = 4;
pub(super) fn clearance_penalty(cells: &Cells, p: [i32; 2]) -> u32 {
    let mut penalty = 0;
    for d in DIRECTIONS {
        let q = adjacent(p, d);
        // Off-map space is not a map object. Temporary walking units are not
        // static geometry: Cells::passable intentionally ignores them.
        if cells.inside(q) && !cells.passable(q) {
            if cells.at(q) & WALL != 0 { return WALL_COST; }
            penalty = OBSTACLE_COST;
        }
    }
    penalty
}
fn clearance_score<'a>(cells: &Cells, path: impl IntoIterator<Item = &'a [u16; 2]>) -> u64 {
    path.into_iter().map(|p| u64::from(clearance_penalty(cells, p.map(i32::from)))).sum()
}
fn modest_detour(old: usize, new: usize) -> bool {
    new <= old.saturating_add((old / 5).max(2))
}

/// Keep ordinary point-move semantics and the original fallback if no
/// sufficiently short, less wall-adjacent route can be found.
pub(super) fn prefer_clearance_route(
    cells: &Cells, start: [i32; 2], end: [i32; 2], repath: bool,
    original: &[[u16; 2]],
) -> Option<VecDeque<[u16; 2]>> {
    let old = clearance_score(cells, original);
    if old == 0 || !cells.inside(start) || !cells.inside(end) || !cells.passable(end) {
        return None;
    }
    let candidate = route(cells, start, end, repath)?;
    (modest_detour(original.len(), candidate.len()) && clearance_score(cells, &candidate) < old)
        .then_some(candidate)
}

// One reverse weighted terrain search for the entire order, computed only
// when an original group approach actually runs beside a wall. It does not
// change the unweighted reachability or the assigned destination slots.
fn wall_distances(cells: &Cells, target: [i32; 2], starts: &[bool], reachable: &[u32]) -> Vec<u32> {
    let mut costs = vec![u32::MAX; cells.word.len()];
    let mut missing = starts.iter().zip(reachable).filter(|(s, d)| **s && **d != u32::MAX).count();
    let mut queue = BinaryHeap::from([Reverse((0u32, target))]);
    costs[cells.index(target)] = 0;
    while let Some(Reverse((cost, p))) = queue.pop() {
        let k = cells.index(p);
        if costs[k] != cost { continue; }
        if starts[k] && reachable[k] != u32::MAX {
            missing -= 1;
            if missing == 0 { break; }
        }
        // Reverse search: the forward step from q enters p.
        let next = cost + 10 + clearance_penalty(cells, p);
        for d in DIRECTIONS {
            let q = adjacent(p, d);
            if !cells.inside(q) || !cells.passable(q) || !step_clear(cells, q, p) { continue; }
            let k = cells.index(q);
            if next < costs[k] {
                costs[k] = next;
                queue.push(Reverse((next, q)));
            }
        }
    }
    costs
}

fn wall_prefix(cells: &Cells, costs: &[u32], start: [i32; 2], end: [i32; 2], radius: i32, traffic: &[u16])
    -> VecDeque<[u16; 2]>
{
    let mut cursor = start;
    let mut path = VecDeque::new();
    while costs[cells.index(cursor)] != u32::MAX
        && costs[cells.index(cursor)] > (radius as u32 + 2) * 10
        && distance(cursor, end) > 30
    {
        let current = costs[cells.index(cursor)];
        let next = DIRECTIONS.iter().map(|&d| adjacent(cursor, d))
            .filter(|&q| step_clear(cells, cursor, q)
                && costs[cells.index(q)].checked_add(10 + clearance_penalty(cells, q)) == Some(current))
            .min_by_key(|&q| (cells.at(q) & OCCUPIED[1] != 0,
                traffic.get(cells.index(q)).copied().unwrap_or(0), distance(q, end), distance(cursor, q), q));
        let Some(q) = next else { break; };
        path.push_back(q.map(|v| v as u16));
        cursor = q;
    }
    path
}

// Do not turn a bridge, an open gate or a one-cell passage into a parking spot.
fn parking(cells: &Cells, p: [i32; 2]) -> bool {
    if !cells.inside(p) || !cells.passable(p) || cells.at(p) & (GATEWAY | BRIDGE) != 0 {
        return false;
    }
    let open = [DIRECTIONS[0], DIRECTIONS[1], DIRECTIONS[2], DIRECTIONS[3]]
        .map(|d| step_clear(cells, p, adjacent(p, d)));
    !(open[0] && open[2] && !open[1] && !open[3]
        || open[1] && open[3] && !open[0] && !open[2])
}

fn collect_rally_fields(
    cells: &Cells, target: [i32; 2], starts: &[bool], needed: usize,
) -> (Vec<[i32; 2]>, Vec<u32>) {
    let mut depth = vec![u32::MAX; cells.word.len()];
    let mut queue = VecDeque::from([target]);
    depth[cells.index(target)] = 0;
    let mut remaining = starts.iter().filter(|&&b| b).count();
    let mut fields = Vec::new();
    let mut cutoff = None;
    while let Some(p) = queue.pop_front() {
        let i = cells.index(p);
        if starts[i] { remaining -= 1; }
        if cutoff.is_none_or(|max| depth[i] <= max)
            && parking(cells, p) && (cells.free(1, p) || starts[i])
        {
            fields.push(p);
            if fields.len() == needed { cutoff = Some(depth[i]); }
        }
        if remaining == 0 && cutoff.is_some_and(|max| depth[i] > max) { break; }
        for d in DIRECTIONS {
            let q = adjacent(p, d);
            if step_clear(cells, p, q) && depth[cells.index(q)] == u32::MAX {
                depth[cells.index(q)] = depth[i] + 1;
                queue.push_back(q);
            }
        }
    }
    fields.sort_unstable_by_key(|&p| (depth[cells.index(p)], distance(p, target), p));
    fields.truncate(needed);
    (fields, depth)
}

/// Pick separate end cells connected to the click. Traverse the terrain once
/// to establish which starts can reach it, ignoring temporary reservations.
pub(super) fn assign(
    sim: &Simulation,
    m: &MissionWorld,
    lib: &ObjectLibrary,
    ids: &[usize],
    click: [u16; 2],
) -> movement::Group {
    let _profile = pf_perf::assign();
    let cells = &sim.gameplay.pathing.cells;
    let target = click.map(i32::from);
    let units: Vec<_> = ids
        .iter()
        .copied()
        .filter(|&i| {
            let o = &m.objects[i];
            let a = &sim.gameplay.actors[i];
            matches!(a.intent,Some(Intent::Move(p)) if p==click)
                && a.move_target.is_none()
                && o.class != class::NINJA
                && lib.layer(o) == 1
                && footprint(lib, o) == [1, 1]
        })
        .collect();
    let mut group = movement::Group::default();
    if units.len() < 2 || !cells.inside(target) || !cells.passable(target) {
        return group;
    }
    let start = |i: usize| [i32::from(m.objects[i].x), i32::from(m.objects[i].y)];
    let mut starts = vec![false; cells.word.len()];
    for &i in &units { starts[cells.index(start(i))] = true; }
    let (fields, depth) = collect_rally_fields(cells, target, &starts, units.len());
    let mut remaining: Vec<_> = units.iter().copied()
        .filter(|&i| depth[cells.index(start(i))] != u32::MAX).collect();
    let mut assigned = BTreeMap::new();
    // A selected unit already on one of the chosen cells can keep it.
    // This leaves its own cell unambiguous and avoids crossovers in place.
    for &end in &fields {
        if let Some(k) = remaining.iter().position(|&i| start(i) == end) {
            assigned.insert(remaining.swap_remove(k), end);
        }
    }
    // Reserve the first free cell in each ring exactly once, with stable IDs
    // breaking ties. Nobody is routed to the centre as a temporary destination.
    for &end in &fields {
        if starts[cells.index(end)] { continue; }
        if let Some((k, _)) = remaining.iter().enumerate()
            .min_by_key(|&(_, &i)| (distance(start(i), end), i)) {
            assigned.insert(remaining.swap_remove(k), end);
        }
    }
    let radius = (units.len() as u32).isqrt() as i32 + 1;
    let mut wall_depth = None;
    let mut traffic = vec![0u16; cells.word.len()];
    // Plan the farther slots first; prefer less used tiles when two legal
    // approaches make equal progress. No extra block or detour is imposed.
    let mut units = units;
    units.sort_unstable_by_key(|&i| (Reverse(distance(start(i),
        assigned.get(&i).copied().unwrap_or_else(|| start(i)))), i));
    for i in units {
        let p = start(i);
        let end = assigned.get(&i).copied().unwrap_or(p);
        group.slots.insert(i, end.map(|v| v as u16));
        // Descend the terrain distances already computed for this command.
        // The last few cells are planned from the unit's actual position.
        let mut cursor = p;
        let mut prefix = VecDeque::new();
        while depth[cells.index(cursor)] != u32::MAX
            && depth[cells.index(cursor)] > radius as u32 + 2 && distance(cursor,end) > 30 {
            let next = DIRECTIONS.iter().map(|&d| adjacent(cursor,d))
                .filter(|&q| step_clear(cells,cursor,q) && depth[cells.index(q)] < depth[cells.index(cursor)])
                .min_by_key(|&q|(cells.at(q)&OCCUPIED[1]!=0, traffic[cells.index(q)], distance(q,end),distance(cursor,q),q));
            let Some(q) = next else {break;};
            prefix.push_back(q.map(|v| v as u16));
            cursor=q;
        }
        let close = clearance_score(cells, &prefix);
        if close != 0 {
            let costs = wall_depth.get_or_insert_with(|| wall_distances(cells, target, &starts, &depth));
            let candidate = wall_prefix(cells, costs, p, end, radius, &traffic);
            if !candidate.is_empty() && modest_detour(prefix.len(), candidate.len())
                && clearance_score(cells, &candidate) < close {
                prefix = candidate;
            }
        }
        for &q in &prefix {
            let n = &mut traffic[cells.index(q.map(i32::from))];
            *n = n.saturating_add(1);
        }
        if !prefix.is_empty(){group.approaches.insert(i,prefix);}
    }
    group
}

/// Search the actual unit's lane. Entering cells are a soft cost on the
/// first plan and a hard exclusion when replanning behind an obstruction.
pub(super) fn route(
    cells: &Cells,
    start: [i32; 2],
    end: [i32; 2],
    repath: bool,
) -> Option<VecDeque<[u16; 2]>> {
    let mut open = BinaryHeap::from([Reverse((distance(start, end), 0u32, start))]);
    let mut cost_to = vec![u32::MAX; cells.word.len()];
    let mut parent = vec![[0u16; 2]; cells.word.len()];
    cost_to[cells.index(start)] = 0;
    while let Some(Reverse((_, cost, p))) = open.pop() {
        if p == end {
            let mut path = VecDeque::new();
            let mut cursor = p;
            while cursor != start {
                path.push_front(cursor.map(|v| v as u16));
                cursor = parent[cells.index(cursor)].map(i32::from);
            }
            return Some(path);
        }
        if cost_to[cells.index(p)] != cost {
            continue;
        }
        for d in DIRECTIONS {
            let q = adjacent(p, d);
            if !step_clear(cells, p, q) {
                continue;
            }
            let bits = cells.at(q);
            let occupied = bits & OCCUPIED[1] != 0;
            if occupied && (repath || bits & TRANSIT[1] == 0) {
                continue;
            }
            let next = cost + distance(p, q) + if occupied { 20 } else { 0 }
                + clearance_penalty(cells, q);
            if cost_to[cells.index(q)] <= next {
                continue;
            }
            cost_to[cells.index(q)] = next;
            parent[cells.index(q)] = p.map(|v| v as u16);
            open.push(Reverse((next + distance(q, end), next, q)));
        }
    }
    None
}

// Search once at the end of bounded retries. Only reachable, unreserved end
// cells near both the original slot and the click can replace a sealed slot.
pub(super) fn alternative(
    cells: &Cells, start: [i32; 2], slot: [i32; 2], click: [i32; 2],
    group: &movement::Group,
) -> Option<([u16; 2], VecDeque<[u16; 2]>)> {
    let radius = (group.slots.len() as u32).isqrt() as i32 + 1;
    let mut queue = VecDeque::from([start]);
    let mut previous = vec![usize::MAX; cells.word.len()];
    previous[cells.index(start)] = cells.index(start);
    while let Some(p) = queue.pop_front() {
        let pos = p.map(|v| v as u16);
        if movement::chebyshev(p, slot) <= 2 && movement::chebyshev(p, click) <= radius
            && parking(cells, p) && (p == start || cells.free(1, p))
            && !group.slots.values().any(|&taken| taken == pos) {
            let mut path = VecDeque::new();
            let mut q = p;
            while q != start {
                path.push_front(q.map(|v| v as u16));
                let k = previous[cells.index(q)];
                q = [(k % cells.side) as i32, (k / cells.side) as i32];
            }
            if clearance_score(cells, &path) != 0 {
                if let Some(candidate) = route(cells, start, p, true) {
                    if modest_detour(path.len(), candidate.len())
                        && clearance_score(cells, &candidate) < clearance_score(cells, &path) {
                        path = candidate;
                    }
                }
            }
            return Some((pos, path));
        }
        for d in DIRECTIONS {
            let q = adjacent(p,d);
            if step_clear(cells,p,q) && cells.free(1,q) && previous[cells.index(q)] == usize::MAX {
                previous[cells.index(q)] = cells.index(p);
                queue.push_back(q);
            }
        }
    }
    None
}

#[cfg(test)]
mod wall_clearance_tests {
    use super::*;
    use super::super::pathing::{BLOCKED, LAND};

    fn open() -> Cells {
        Cells { side: 24, word: vec![LAND; 24 * 24], trunks: 0, marks: Vec::new() }
    }

    #[test]
    fn open_wall_keeps_a_tile_of_clearance() {
        let mut cells = open();
        for y in 5..15 { cells.set([10, y], WALL | BLOCKED, true); }
        let path = route(&cells, [2, 9], [18, 9], false).unwrap();
        assert_eq!(path.back(), Some(&[18, 9]));
        assert_eq!(clearance_score(&cells, &path), 0);
        let mut p = [2, 9];
        for q in path { let q = q.map(i32::from); assert!(step_clear(&cells, p, q)); p = q; }
    }

    #[test]
    fn one_tile_corridor_remains_passable() {
        let mut cells = open();
        for x in 10..13 { for y in 0..24 {
            if y != 10 { cells.set([x, y], WALL | BLOCKED, true); }
        }}
        let path = route(&cells, [2, 10], [18, 10], false).unwrap();
        assert_eq!(path.back(), Some(&[18, 10]));
        assert!(path.contains(&[11, 10]));
        assert!(clearance_score(&cells, &path) > 0);
    }

    #[test]
    fn shared_approach_can_choose_wall_clearance() {
        let mut cells = open();
        for y in 5..15 { cells.set([10, y], WALL | BLOCKED, true); }
        let target = [18, 9];
        let mut starts = vec![false; cells.word.len()];
        for p in [[2, 9], [2, 10]] { starts[cells.index(p)] = true; }
        let reachable = vec![0; cells.word.len()];
        let costs = wall_distances(&cells, target, &starts, &reachable);
        for start in [[2, 9], [2, 10]] {
            let prefix = wall_prefix(&cells, &costs, start, target, 2, &[]);
            assert!(!prefix.is_empty());
            assert_eq!(clearance_score(&cells, &prefix), 0);
            let mut p = start;
            for q in prefix { let q = q.map(i32::from); assert!(step_clear(&cells, p, q)); p = q; }
        }
    }
}

#[cfg(test)]
mod gather_slots_tests {
    use super::*;
    use super::super::pathing::{BLOCKED, LAND};

    fn flat() -> Cells {
        Cells { side: 24, word: vec![LAND; 24*24], trunks: 0, marks: vec![] }
    }
    #[test]
    fn center_then_eight_and_outer_rings() {
        let cells = flat();
        let starts = vec![false; cells.word.len()];
        let target = [12,12];
        let (fields, _) = collect_rally_fields(&cells, target, &starts, 50);
        assert_eq!(fields.len(), 50);
        assert_eq!(fields[0], target);
        assert_eq!(fields.iter().filter(|&&p| movement::chebyshev(p,target)<=1).count(), 9);
        assert_eq!(fields.iter().filter(|&&p| movement::chebyshev(p,target)<=2).count(), 25);
        assert_eq!(fields.iter().collect::<BTreeSet<_>>().len(), 50);
    }
    #[test]
    fn occupied_center_moves_out_to_first_ring() {
        let mut cells = flat();
        let starts = vec![false; cells.word.len()];
        let target = [12,12];
        cells.set(target, OCCUPIED[1], true);
        let (fields, _) = collect_rally_fields(&cells, target, &starts, 8);
        assert_eq!(fields.len(), 8);
        assert!(fields.iter().all(|&p| movement::chebyshev(p,target)==1));
    }
    #[test]
    fn gate_and_corridor_are_routes_not_destinations() {
        let mut cells = flat();
        for x in 9..=14 { for y in 0..24 {
            if y != 12 { cells.set([x,y], BLOCKED, true); }
        }}
        let target = [12,12];
        cells.set(target, GATEWAY, true);
        let mut starts = vec![false; cells.word.len()];
        starts[cells.index([8,12])] = true;
        let (fields, depth) = collect_rally_fields(&cells, target, &starts, 12);
        assert_eq!(fields.len(), 12);
        assert!(fields.iter().all(|&p| p[0] < 9 || p[0] > 14));
        assert_ne!(depth[cells.index([15,12])], u32::MAX);
    }
}

#[cfg(test)]
mod terrain_clearance_tests {
    use super::*;
    use super::super::pathing::{BLOCKED, LAND, STATIC, WATER};

    fn flat() -> Cells {
        Cells { side: 24, word: vec![LAND; 24*24], trunks: 0, marks: vec![] }
    }
    #[test]
    fn marks_structures_water_and_trees_but_not_moving_units() {
        let mut cells = flat();
        let tile = [10,10];
        for bits in [BLOCKED, STATIC | OCCUPIED[1], 31 << 11] {
            cells.set(tile, bits, true);
            assert_eq!(clearance_penalty(&cells,[9,10]), OBSTACLE_COST);
            cells.set(tile, bits, false);
        }
        cells.word[10*24+10] = WATER;
        assert_eq!(clearance_penalty(&cells,[9,10]), OBSTACLE_COST);
        cells.word[10*24+10] = LAND | OCCUPIED[1] | TRANSIT[1];
        assert_eq!(clearance_penalty(&cells,[9,10]), 0);
    }
    #[test]
    fn solid_non_wall_can_be_avoided_with_an_early_turn() {
        let mut cells = flat();
        for y in 5..15 { cells.set([10,y], BLOCKED, true); }
        let path = route(&cells,[2,9],[18,9],false).unwrap();
        assert_eq!(path.back(),Some(&[18,9]));
        assert_eq!(clearance_score(&cells,&path),0);
    }
    #[test]
    fn optional_clearance_does_not_close_a_bridge() {
        let mut cells = flat();
        for y in 0..24 { cells.word[y*24+11] = WATER; }
        cells.set([11,10], BRIDGE, true);
        let path = route(&cells,[2,10],[18,10],false).unwrap();
        assert_eq!(path.back(),Some(&[18,10]));
        assert!(path.contains(&[11,10]));
    }
}
