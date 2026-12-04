//! Point orders for groups of single-cell ground units.
use super::pathing::{Cells, OCCUPIED, TRANSIT};
use super::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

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
    let starts: HashSet<_> = units.iter().map(|&i| start(i)).collect();
    let mut missing = starts.clone();
    let mut queue = VecDeque::from([target]);
    let mut depth = vec![u32::MAX; cells.side*cells.side];
    depth[cells.index(target)] = 0;
    let mut free = Vec::new();
    let radius = (units.len() as u32).isqrt() as i32 + 1;
    while let Some(p) = queue.pop_front() {
        missing.remove(&p);
        if free.len() < units.len() * 3 && (cells.free(1, p) || starts.contains(&p)) {
            free.push(p);
        }
        if missing.is_empty() && free.len() >= units.len() * 3 {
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
    for i in units {
        let p = start(i);
        let end = if missing.contains(&p) || free.is_empty() {
            p
        } else {
            let ideal =
                [0, 1].map(|axis| target[axis] + (p[axis] - centre[axis]).clamp(-radius, radius));
            let k = free
                .iter()
                .enumerate()
                .min_by_key(|(_, q)| (distance(**q, ideal), distance(**q, target), **q))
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
    let mut visited = HashMap::from([(start, (0u32, start))]);
    while let Some(Reverse((_, cost, p))) = open.pop() {
        if p == end {
            let mut path = VecDeque::new();
            let mut cursor = p;
            while cursor != start {
                path.push_front(cursor.map(|v| v as u16));
                cursor = visited[&cursor].1;
            }
            return Some(path);
        }
        if visited[&p].0 != cost {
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
            let next = cost + distance(p, q) + if occupied { 20 } else { 0 };
            if visited.get(&q).is_some_and(|&(old, _)| old <= next) {
                continue;
            }
            visited.insert(q, (next, p));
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
