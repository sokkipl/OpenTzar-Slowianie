//! Optional player formations: destination geometry, not a second pathfinder.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Formation {
    Line,
    Wedge,
    Turtle,
    DoubleLine,
}

impl Formation {
    pub const ALL: [Self; 4] = [Self::Line, Self::Wedge, Self::Turtle, Self::DoubleLine];

    pub fn order(self) -> &'static str {
        match self {
            Self::Line => "ot_formation_line",
            Self::Wedge => "ot_formation_wedge",
            Self::Turtle => "ot_formation_turtle",
            Self::DoubleLine => "ot_formation_double",
        }
    }

    pub fn label(self, polish: bool) -> &'static str {
        match (self, polish) {
            (Self::Line, true) => "Linia",
            (Self::Wedge, true) => "Klin",
            (Self::Turtle, true) => "Żółw",
            (Self::DoubleLine, true) => "Podwójna linia",
            (Self::Line, false) => "Line",
            (Self::Wedge, false) => "Wedge",
            (Self::Turtle, false) => "Turtle",
            (Self::DoubleLine, false) => "Double line",
        }
    }
}

pub(super) fn requested() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("OT_FORMATIONS").as_deref() == Ok("1"))
}

fn row(out: &mut Vec<[i32; 2]>, count: usize, depth: i32) {
    for x in 0..count as i32 {
        out.push([x - count as i32 / 2, depth]);
    }
}

fn ceil_root(n: usize) -> usize {
    let k = n.isqrt();
    k + usize::from(k * k < n)
}

#[derive(Clone, Debug)]
pub(super) struct Layout {
    /// Front/outer slots take melee first, the remaining slots take ranged.
    pub slots: Vec<[i32; 2]>,
    pub open_turtle: bool,
}

pub(super) fn layout(kind: Formation, melee: usize, ranged: usize) -> Layout {
    let n = melee + ranged;
    let mut slots = Vec::with_capacity(n);
    let mut open_turtle = false;
    match kind {
        Formation::Line => {
            let width = (ceil_root(n) * 2).clamp(3, 12);
            let mut depth = 0;
            for mut count in [melee, ranged] {
                while count != 0 {
                    let k = count.min(width);
                    row(&mut slots, k, depth);
                    count -= k;
                    depth += 1;
                }
            }
        }
        Formation::Wedge => {
            let mut remaining = n;
            let mut depth = 0;
            while remaining != 0 {
                let k = remaining.min((depth as usize + 1).min(12));
                row(&mut slots, k, depth);
                remaining -= k;
                depth += 1;
            }
        }
        Formation::DoubleLine => {
            // At least four members are needed for four nonempty rows.
            let front = n.div_ceil(2);
            let back = n / 2;
            for (count, depth) in [(front, 0), (back, 4)] {
                row(&mut slots, count.div_ceil(2), depth);
                row(&mut slots, count / 2, depth + 1);
            }
        }
        Formation::Turtle if n < 4 => {
            let mut small = layout(Formation::Line, melee, ranged);
            small.open_turtle = true;
            return small;
        }
        Formation::Turtle => {
            // Leave room inside for ranged units even when the perimeter cannot
            // be filled; keep genuine gaps instead of counting archers as shields.
            let w = ceil_root(n).max(if melee > 0 && ranged > 0 {
                ceil_root(ranged) + 2
            } else {
                2
            }) as i32;
            let mut ring = Vec::new();
            for x in 0..w { ring.push([x, 0]); }
            for y in 1..w { ring.push([w-1, y]); }
            for x in (0..w-1).rev() { ring.push([x, w-1]); }
            for y in (1..w-1).rev() { ring.push([0, y]); }
            let guards = if melee == 0 { n.min(ring.len()) } else { melee.min(ring.len()) };
            open_turtle = melee < ring.len();
            for j in 0..guards {
                slots.push(ring[j * ring.len() / guards]);
            }
            // In a ranged-only selection there is no role boundary and any
            // open perimeter positions can be occupied by ranged units.
            for y in 1..w-1 {
                for x in 1..w-1 {
                    if slots.len() < n { slots.push([x, y]); }
                }
            }
        }
    }
    debug_assert_eq!(slots.len(), n);
    if let Some(min_y) = slots.iter().map(|p| p[1]).min() {
        let middle_y = (min_y + slots.iter().map(|p| p[1]).max().unwrap()) / 2;
        let middle_x = if kind == Formation::Turtle { slots.iter().map(|p| p[0]).max().unwrap() / 2 } else { 0 };
        for p in &mut slots {
            p[0] -= middle_x;
            p[1] -= middle_y;
        }
    }
    Layout { slots, open_turtle }
}

pub(super) fn forward(origin: [i32; 2], target: [i32; 2]) -> [i32; 2] {
    let dx = target[0] - origin[0];
    let dy = target[1] - origin[1];
    if dx.abs() > dy.abs() { [dx.signum(), 0] }
    else if dy != 0 { [0, dy.signum()] }
    else { [0, -1] }
}

pub(super) fn place(center: [i32; 2], forward: [i32; 2], slot: [i32; 2]) -> [i32; 2] {
    [center[0] - forward[1] * slot[0] - forward[0] * slot[1],
     center[1] + forward[0] * slot[0] - forward[1] * slot[1]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_four_keep_every_unit_and_use_unique_slots() {
        for kind in Formation::ALL {
            for n in 0..=50 {
                for ranged in 0..=n {
                    let l = layout(kind, n-ranged, ranged);
                    for f in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
                        let slots: BTreeSet<_> = l.slots.iter().map(|&s| place([32, 32], f, s)).collect();
                        assert_eq!(l.slots.len(), n);
                        assert_eq!(slots.len(), n);
                    }
                }
            }
        }
    }

    #[test]
    fn line_keeps_melee_ahead_even_with_unequal_ratios() {
        for melee in [5, 20] {
            let l = layout(Formation::Line, melee, 25-melee);
            assert!(l.slots[..melee].iter().map(|p| p[1]).max()
                  < l.slots[melee..].iter().map(|p| p[1]).min());
        }
    }

    #[test]
    fn wedge_and_double_line_match_the_icon_shapes() {
        let l = layout(Formation::Wedge, 6, 4);
        let got: Vec<_> = l.slots.chunk_by(|a,b| a[1] == b[1]).map(|r| r.len()).collect();
        assert_eq!(got, [1, 2, 3, 4]);
        let l = layout(Formation::DoubleLine, 8, 8);
        let got: Vec<_> = l.slots.chunk_by(|a,b| a[1] == b[1]).map(|r| (r[0][1],r.len())).collect();
        assert_eq!(got, [(-2,4),(-1,4),(2,4),(3,4)]);
    }

    #[test]
    fn turtle_keeps_ranged_inside_and_reports_an_open_perimeter() {
        let closed = layout(Formation::Turtle, 20, 5);
        assert!(!closed.open_turtle);
        let open = layout(Formation::Turtle, 5, 20);
        assert!(open.open_turtle);
        let min_x = open.slots.iter().map(|p| p[0]).min().unwrap();
        let max_x = open.slots.iter().map(|p| p[0]).max().unwrap();
        assert!(open.slots[5..].iter().all(|p| p[0] > min_x && p[0] < max_x));
    }
}
