//! Point orders for groups of single-cell ground units.
use super::pathing::{Cells, OCCUPIED, TRANSIT, WALL};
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

// A preference, never a change to the set of legal cells. Include diagonal
// neighbours so the unit can leave a whole tile at the end of a wall too.
const WALL_COST: u32 = 6;
pub(super) fn wall_penalty(cells: &Cells, p: [i32; 2]) -> u32 {
    if DIRECTIONS.iter().any(|&d| {
        let q = adjacent(p, d);
        cells.inside(q) && cells.at(q) & WALL != 0 && !cells.passable(q)
    }) { WALL_COST } else { 0 }
}
fn wall_steps<'a>(cells: &Cells, path: impl IntoIterator<Item = &'a [u16; 2]>) -> usize {
    path.into_iter().filter(|&&p| wall_penalty(cells, p.map(i32::from)) != 0).count()
}
fn modest_detour(old: usize, new: usize) -> bool {
    new <= old.saturating_add((old / 5).max(2))
}

/// Keep ordinary point-move semantics and the original fallback if no
/// sufficiently short, less wall-adjacent route can be found.
pub(super) fn prefer_wall_route(
    cells: &Cells, start: [i32; 2], end: [i32; 2], repath: bool,
    original: &[[u16; 2]],
) -> Option<VecDeque<[u16; 2]>> {
    let old = wall_steps(cells, original);
    if old == 0 || !cells.inside(start) || !cells.inside(end) || !cells.passable(end) {
        return None;
    }
    let candidate = route(cells, start, end, repath)?;
    (modest_detour(original.len(), candidate.len()) && wall_steps(cells, &candidate) < old)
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
        let next = cost + 10 + wall_penalty(cells, p);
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

fn wall_prefix(cells: &Cells, costs: &[u32], start: [i32; 2], end: [i32; 2], radius: i32)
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
                && costs[cells.index(q)].checked_add(10 + wall_penalty(cells, q)) == Some(current))
            .min_by_key(|&q| (cells.at(q) & OCCUPIED[1] != 0, distance(q, end), distance(cursor, q), q));
        let Some(q) = next else { break; };
        path.push_back(q.map(|v| v as u16));
        cursor = q;
    }
    path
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
    let mut missing = 0;
    for &i in &units {
        let index = cells.index(start(i));
        if !starts[index] {
            starts[index] = true;
            missing += 1;
        }
    }
    let mut queue = VecDeque::from([target]);
    let mut depth = vec![u32::MAX; cells.side*cells.side];
    depth[cells.index(target)] = 0;
    let mut free = Vec::new();
    let radius = (units.len() as u32).isqrt() as i32 + 1;
    while let Some(p) = queue.pop_front() {
        let index = cells.index(p);
        if starts[index] {
            missing -= 1;
        }
        if free.len() < units.len() * 3 && (cells.free(1, p) || starts[index]) {
            free.push(p);
        }
        if missing == 0 && free.len() >= units.len() * 3 {
            break;
        }
        for d in DIRECTIONS {
            let q = adjacent(p, d);
            if cells.inside(q) && depth[cells.index(q)] == u32::MAX && step_clear(cells,p,q) {
                depth[cells.index(q)] = depth[cells.index(p)] + 1;
                queue.push_back(q);
            }
        }
    }
    let n = units.len() as i64;
    let centre = [0, 1].map(|axis| {
        ((units
            .iter()
            .map(|&i| i64::from(start(i)[axis]))
            .sum::<i64>()
            + n / 2)
            / n) as i32
    });
    let mut wall_depth = None;
    for i in units {
        let p = start(i);
        let end = if depth[cells.index(p)] == u32::MAX || free.is_empty() {
            p
        } else {
            let ideal =
                [0, 1].map(|axis| target[axis] + (p[axis] - centre[axis]).clamp(-radius, radius));
            let k = free
                .iter()
                .enumerate()
                .min_by_key(|(_, q)| (movement::chebyshev(**q, target) > radius, distance(**q, ideal), distance(**q, target), **q))
                .unwrap()
                .0;
            free.swap_remove(k)
        };
        group.slots.insert(i, end.map(|v| v as u16));
        // Descend the terrain distances already computed for this command.
        // The last few cells are planned from the unit's actual position.
        let mut cursor = p;
        let mut prefix = VecDeque::new();
        while depth[cells.index(cursor)] != u32::MAX
            && depth[cells.index(cursor)] > radius as u32 + 2 && distance(cursor,end) > 30 {
            let next = DIRECTIONS.iter().map(|&d| adjacent(cursor,d))
                .filter(|&q| step_clear(cells,cursor,q) && depth[cells.index(q)] < depth[cells.index(cursor)])
                .min_by_key(|&q|(cells.at(q)&OCCUPIED[1]!=0, distance(q,end),distance(cursor,q),q));
            let Some(q) = next else {break;};
            prefix.push_back(q.map(|v| v as u16));
            cursor=q;
        }
        let close = wall_steps(cells, &prefix);
        if close != 0 {
            let costs = wall_depth.get_or_insert_with(|| wall_distances(cells, target, &starts, &depth));
            let candidate = wall_prefix(cells, costs, p, end, radius);
            if !candidate.is_empty() && modest_detour(prefix.len(), candidate.len())
                && wall_steps(cells, &candidate) < close {
                prefix = candidate;
            }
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
    let has_walls = cells.word.iter().any(|&w| w & WALL != 0);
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
                + if has_walls { wall_penalty(cells, q) } else { 0 };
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
            && !group.slots.values().any(|&taken| taken == pos) {
            let mut path = VecDeque::new();
            let mut q = p;
            while q != start {
                path.push_front(q.map(|v| v as u16));
                let k = previous[cells.index(q)];
                q = [(k % cells.side) as i32, (k / cells.side) as i32];
            }
            if wall_steps(cells, &path) != 0 {
                if let Some(candidate) = route(cells, start, p, true) {
                    if modest_detour(path.len(), candidate.len())
                        && wall_steps(cells, &candidate) < wall_steps(cells, &path) {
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
        assert_eq!(wall_steps(&cells, &path), 0);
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
        assert!(wall_steps(&cells, &path) > 0);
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
            let prefix = wall_prefix(&cells, &costs, start, target, 2);
            assert!(!prefix.is_empty());
            assert_eq!(wall_steps(&cells, &prefix), 0);
            let mut p = start;
            for q in prefix { let q = q.map(i32::from); assert!(step_clear(&cells, p, q)); p = q; }
        }
    }
}
