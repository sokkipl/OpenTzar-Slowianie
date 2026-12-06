//! Optional player formations: destination geometry, not a second pathfinder.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Formation {
    Line,
    Wedge,
    Turtle,
    DoubleLine,
    ShieldWall,
    Phalanx,
    Checker,
    Corridors,
    ObliqueLeft,
    ObliqueRight,
    Rhombus,
    Wings,
    Arc,
    Loose,
    Triple,
}

impl Formation {
    pub const BASIC: [Self; 4] = [Self::Line, Self::Wedge, Self::Turtle, Self::DoubleLine];
    pub const INFANTRY: [Self; 5] = [Self::ShieldWall, Self::Phalanx, Self::Checker, Self::Corridors, Self::Loose];
    pub const MIXED: [Self; 6] = [Self::ObliqueLeft, Self::ObliqueRight, Self::Rhombus, Self::Wings, Self::Arc, Self::Triple];
    pub const ALL: [Self; 15] = [
        Self::Line, Self::Wedge, Self::Turtle, Self::DoubleLine,
        Self::ShieldWall, Self::Phalanx, Self::Checker, Self::Corridors, Self::Loose,
        Self::ObliqueLeft, Self::ObliqueRight, Self::Rhombus, Self::Wings, Self::Arc, Self::Triple,
    ];

    pub fn available(self, count: usize, mounted: usize) -> bool {
        match self {
            Self::Rhombus => mounted >= 4,
            Self::Triple => count >= 9,
            _ => count >= 2,
        }
    }

    pub fn requirement(self, polish: bool) -> &'static str {
        match (self, polish) {
            (Self::Rhombus, true) => "Potrzeba co najmniej 4 jednostek jazdy",
            (Self::Rhombus, false) => "Requires at least 4 cavalry units",
            (Self::Triple, true) => "Potrzeba co najmniej 9 jednostek",
            (Self::Triple, false) => "Requires at least 9 units",
            (_, true) => "Zaznacz co najmniej 2 jednostki",
            (_, false) => "Select at least 2 units",
        }
    }

    pub fn order(self) -> &'static str {
        match self {
            Self::Line => "ot_formation_line",
            Self::Wedge => "ot_formation_wedge",
            Self::Turtle => "ot_formation_turtle",
            Self::DoubleLine => "ot_formation_double",
            Self::ShieldWall => "ot_formation_shield",
            Self::Phalanx => "ot_formation_phalanx",
            Self::Checker => "ot_formation_checker",
            Self::Corridors => "ot_formation_corridors",
            Self::ObliqueLeft => "ot_formation_oblique_left",
            Self::ObliqueRight => "ot_formation_oblique_right",
            Self::Rhombus => "ot_formation_rhombus",
            Self::Wings => "ot_formation_wings",
            Self::Arc => "ot_formation_arc",
            Self::Loose => "ot_formation_loose",
            Self::Triple => "ot_formation_triple",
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
            (Self::ShieldWall, true) => "Ściana tarcz",
            (Self::ShieldWall, false) => "Shield wall",
            (Self::Phalanx, true) => "Falanga",
            (Self::Phalanx, false) => "Phalanx",
            (Self::Checker, true) => "Rzymska szachownica",
            (Self::Checker, false) => "Roman checkerboard",
            (Self::Corridors, true) => "Korytarze Scypiona",
            (Self::Corridors, false) => "Scipio’s lanes",
            (Self::ObliqueLeft, true) => "Szyk skośny: lewe skrzydło",
            (Self::ObliqueLeft, false) => "Oblique: left wing",
            (Self::ObliqueRight, true) => "Szyk skośny: prawe skrzydło",
            (Self::ObliqueRight, false) => "Oblique: right wing",
            (Self::Rhombus, true) => "Romb tesalski",
            (Self::Rhombus, false) => "Thessalian diamond",
            (Self::Wings, true) => "Skrzydła",
            (Self::Wings, false) => "Wings",
            (Self::Arc, true) => "Łuk strzelców",
            (Self::Arc, false) => "Archer arc",
            (Self::Loose, true) => "Rozsypka",
            (Self::Loose, false) => "Loose order",
            (Self::Triple, true) => "Potrójny klin",
            (Self::Triple, false) => "Triple wedge",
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
        _ => unreachable!("legacy layout is only for the four basic formations"),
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
        for kind in Formation::BASIC {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Role { Melee, Ranged, Mounted }

pub(super) fn plan(kind: Formation, melee: usize, ranged: usize, mounted: usize)
    -> Option<(Layout, Vec<Role>)>
{
    use Role::*;
    let n = melee + ranged + mounted;
    if !kind.available(n, mounted) { return None; }
    let mut roles = Vec::with_capacity(n);
    let mut slots = Vec::with_capacity(n);
    let push_roles = |out: &mut Vec<Role>, a: usize, b: usize, c: usize| {
        out.extend(std::iter::repeat_n(Melee, a));
        out.extend(std::iter::repeat_n(Mounted, c));
        out.extend(std::iter::repeat_n(Ranged, b));
    };
    if Formation::BASIC.contains(&kind) {
        debug_assert_eq!(mounted, 0); // Keep the TEST01 melee/ranged split.
        push_roles(&mut roles, melee, ranged, 0);
        return Some((layout(kind, melee, ranged), roles));
    }
    let line = |out: &mut Vec<[i32; 2]>, count: usize, width: usize, depth: &mut i32| {
        for k in (0..count).step_by(width) {
            row(out, (count-k).min(width), *depth);
            *depth += 1;
        }
    };
    let width = ceil_root(n);
    match kind {
        Formation::ShieldWall | Formation::Phalanx => {
            let width = if kind == Formation::ShieldWall { (2 * width + 1).clamp(4, 17) } else { width.clamp(2, 12) };
            let mut depth = 0;
            line(&mut slots, melee + mounted, width, &mut depth);
            line(&mut slots, ranged, width, &mut depth);
            push_roles(&mut roles, melee, ranged, mounted);
        }
        Formation::Checker | Formation::Corridors => {
            // Fixed width per block; next band offsets by half a stride only in the checkerboard.
            let block = width.div_ceil(2).clamp(2, 7);
            let columns = if n < 8 { 2 } else { 3 };
            let band = block * 2 * columns;
            for k in 0..n {
                let b = k / band;
                let local = k % band;
                let col = (local / block) % columns;
                let x = col * (block + 2) + local % block;
                let stagger = if kind == Formation::Checker && b % 2 == 1 { (block + 2) / 2 } else { 0 };
                slots.push([(x + stagger) as i32, (3 * b + local / (columns * block)) as i32]);
            }
            push_roles(&mut roles, melee, ranged, mounted);
        }
        Formation::ObliqueLeft | Formation::ObliqueRight => {
            let width = (width * 2).clamp(3, 14);
            let mut depth = 0;
            line(&mut slots, melee + mounted, width, &mut depth);
            line(&mut slots, ranged, width, &mut depth);
            for p in &mut slots {
                let offset = (p[0] + width as i32 / 2) / 2;
                p[1] += if kind == Formation::ObliqueLeft { offset } else { -offset };
            }
            push_roles(&mut roles, melee, ranged, mounted);
        }
        Formation::Rhombus => {
            // Fill smallest centred diamond with enough cells. Drop paired
            // outside cells before any inner ones if the last ring is partial.
            let mut radius = 1i32;
            while (1 + 2*radius*(radius+1)) < mounted as i32 { radius += 1; }
            let mut diamond: Vec<_> = (-radius..=radius).flat_map(|y|
                (-(radius-y.abs())..=radius-y.abs()).map(move |x| [x,y])
            ).collect();
            // Keep the two tips, then favour inner cells. Alternate left/right ties.
            diamond.sort_by_key(|&[x,y]| (i32::from(!((x == 0 && y.abs() == radius) || (y == 0 && x.abs() == radius))), x.abs()+y.abs(), y.abs(), y, x));
            slots.extend(diamond.into_iter().take(mounted));
            roles.extend(std::iter::repeat_n(Mounted, mounted));
            let mut depth = radius + 2;
            line(&mut slots, melee, width.clamp(2, 12), &mut depth);
            line(&mut slots, ranged, width.clamp(2, 12), &mut depth);
            push_roles(&mut roles, melee, ranged, 0);
        }
        Formation::Wings => {
            let center_width = ceil_root(melee.max(ranged)).clamp(2, 12);
            let mut depth = 0;
            line(&mut slots, melee, center_width, &mut depth);
            line(&mut slots, ranged, center_width, &mut depth);
            push_roles(&mut roles, melee, ranged, 0);
            let files = ceil_root(mounted.div_ceil(2)).clamp(1, 8);
            for k in 0..mounted {
                let local = k / 2;
                let side = if k % 2 == 0 { -1 } else { 1 };
                slots.push([side * (center_width as i32 / 2 + 2 + (local % files) as i32), (local / files) as i32]);
                roles.push(Mounted);
            }
            if mounted == 0 && n >= 4 {
                // Leave a visible centre passage even without cavalry.
                for p in &mut slots { p[0] += if p[0] < 0 { -1 } else { 1 }; }
            }
        }
        Formation::Arc => {
            let span = (width * 2 + 1).clamp(3, 17) as i32;
            let archers = if ranged == 0 { n } else { ranged };
            for k in 0..archers {
                let x = (k as i32 % span) - span / 2;
                slots.push([x, (k as i32 / span) * 2 - x.abs() / 2]);
                roles.push(if ranged != 0 { Ranged } else if k < melee { Melee } else { Mounted });
            }
            for (count, role) in [(if ranged == 0 { 0 } else { melee }, Melee),
                                  (if ranged == 0 { 0 } else { mounted }, Mounted)] {
                for _ in 0..count {
                    let k = slots.len() - ranged;
                    let side = if k % 2 == 0 { -1 } else { 1 };
                    slots.push([side * (span / 2 + 1 + (k / 2 % 2) as i32),
                                -span / 4 + (k / 4) as i32]);
                    roles.push(role);
                }
            }
        }
        Formation::Loose => {
            let stride = width.clamp(2, 12);
            for k in 0..n {
                let depth = k / stride;
                slots.push([2 * (k % stride) as i32 + (depth % 2) as i32, 2 * depth as i32]);
            }
            push_roles(&mut roles, melee, ranged, mounted);
        }
        Formation::Triple => {
            let cap = ceil_root(n.div_ceil(3)).clamp(2, 9);
            let stride = (cap + 2) as i32;
            // Keep the three mini-wedges balanced on every rank.
            let (mut depth, mut remaining) = (0, n);
            while remaining != 0 {
                let row_width = (depth as usize + 1).min(cap);
                for (i, offset) in [-stride, 0, stride].into_iter().enumerate() {
                    let k = remaining.div_ceil(3-i).min(row_width);
                    let begin = slots.len();
                    row(&mut slots, k, depth);
                    for p in &mut slots[begin..] { p[0] += offset; }
                    remaining -= k;
                }
                depth += 1;
            }
            push_roles(&mut roles, melee, ranged, mounted);
        }
        _ => unreachable!("basic formations handled above"),
    }
    for axis in 0..2 {
        let low = slots.iter().map(|p| p[axis]).min().unwrap();
        let high = slots.iter().map(|p| p[axis]).max().unwrap();
        let center = low + (high-low)/2;
        for p in &mut slots { p[axis] -= center; }
    }
    debug_assert_eq!(slots.len(), n);
    debug_assert_eq!(roles.len(), n);
    Some((Layout { slots, open_turtle: false }, roles))
}

#[cfg(test)]
mod extended_tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn formation_extended_conserves_roles_and_unique_slots() {
        for kind in Formation::ALL.into_iter().filter(|k| !Formation::BASIC.contains(k)) {
            for n in 2..=55 {
                for (m, r, c) in [(n, 0, 0), (0, n, 0), (0, 0, n), (n/3, n/3, n-2*(n/3)),
                                     (n-1, 1, 0), (1, n-1, 0), (1, 0, n-1)] {
                    let Some((l, roles)) = plan(kind, m, r, c) else {
                        assert!(!kind.available(n, c)); continue;
                    };
                    assert_eq!(l.slots.len(), n);
                    assert_eq!(roles.iter().filter(|&&v| v == Role::Mounted).count(), c);
                    assert_eq!(roles.iter().filter(|&&v| v == Role::Ranged).count(), r);
                    assert_eq!(roles.iter().filter(|&&v| v == Role::Melee).count(), m);
                    for facing in [[0,-1], [1,0], [0,1], [-1,0]] {
                        let uniq: BTreeSet<_> = l.slots.iter().map(|&s| place([32,32], facing, s)).collect();
                        assert_eq!(uniq.len(), n, "{kind:?} for {n} units");
                    }
                }
            }
        }
    }

    #[test]
    fn formation_cavalry_uses_wings_and_rhombus_keeps_the_foot_behind() {
        let (w, roles) = plan(Formation::Wings, 12, 8, 8).unwrap();
        for (slot, role) in w.slots.iter().zip(roles) {
            assert_eq!(slot[0].abs() >= 4, role == Role::Mounted);
        }
        let (d, roles) = plan(Formation::Rhombus, 12, 8, 8).unwrap();
        assert_eq!(&roles[..8], &[Role::Mounted; 8]);
        assert!(d.slots[..8].iter().map(|p|p[1]).max() < d.slots[8..].iter().map(|p|p[1]).min());
        assert!(plan(Formation::Rhombus, 25, 3, 3).is_none());
        assert!(plan(Formation::Triple, 7, 0, 1).is_none());
    }

    fn rows(k: Formation) -> BTreeMap<i32, BTreeSet<i32>> {
        let mut rows = BTreeMap::<i32,BTreeSet<_>>::new();
        for [x,y] in plan(k, 36, 0, 0).unwrap().0.slots {
            rows.entry(y).or_default().insert(x);
        }
        rows
    }

    #[test]
    fn formation_corridors_stay_aligned_but_checker_offsets_and_oblique_mirrors() {
        let corridors = rows(Formation::Corridors);
        let full: Vec<_> = corridors.values().filter(|s| s.len() == 9).collect();
        assert!(full.len() >= 3 && full.windows(2).all(|p| p[0] == p[1]));
        let checker = rows(Formation::Checker);
        let full: Vec<_> = checker.values().filter(|s| s.len() == 9).collect();
        assert!(full.len() >= 3 && full[0] != full[2]);
        let l = plan(Formation::ObliqueLeft, 16, 0, 0).unwrap().0;
        let r = plan(Formation::ObliqueRight, 16, 0, 0).unwrap().0;
        let lead = |s: &Layout, right: bool| {
            let edge = s.slots.iter().map(|p| if right { p[0] } else { -p[0] }).max().unwrap();
            s.slots.iter().filter(|p| if right { p[0] == edge } else { -p[0] == edge }).map(|p|p[1]).min().unwrap()
        };
        assert!(lead(&l, false) < lead(&l, true));
        assert!(lead(&r, true) < lead(&r, false));
    }
}
