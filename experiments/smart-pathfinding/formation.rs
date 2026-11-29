//! Experimental geometry only; no engine integration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formation { Line, DoubleRank, Column, Wedge, Square, Loose }

/// Returns unique local slots (x lateral, y depth behind front).
/// Coordinates in grid cells; callers must validate terrain and footprint.
pub fn slots(kind: Formation, count: usize, spacing: i32) -> Vec<[i32; 2]> {
    let n = count.min(4096);
    let s = spacing.clamp(1, 1024);
    let mut out = Vec::with_capacity(n);
    let row = |out: &mut Vec<[i32;2]>, width: usize, depth: usize, step: i32| {
        for i in 0..width {
            out.push([(2*i as i32 - width as i32 + 1)*step, depth as i32*step*2]);
        }
    };
    match kind {
        Formation::Line => row(&mut out,n,0,s),
        Formation::DoubleRank | Formation::Column | Formation::Loose => {
            let width = match kind {
                Formation::DoubleRank => (n+1)/2,
                Formation::Column => 2,
                _ => (1..=64).find(|w| w*w >= n).unwrap_or(64),
            }.max(1);
            let step = if kind == Formation::Loose { s*2 } else { s };
            while out.len() < n {
                let depth = out.len()/width;
                let remaining = n-out.len();
                row(&mut out,width.min(remaining),depth,step);
            }
        }
        Formation::Wedge => {
            let mut depth = 0;
            while out.len() < n {
                let remaining = n-out.len();
                row(&mut out,(depth+1).min(remaining),depth,s);
                depth += 1;
            }
        }
        Formation::Square => {
            if n == 0 { return out; }
            let side = (1..=65).find(|w| if *w == 1 { n <= 1 } else { 4*(w-1) >= n }).unwrap_or(65);
            // Large groups occupy concentric square rings, starting outside.
            // side may be bounded; fill inner positions if perimeter is insufficient.
            let side = if n > 256 { 64 } else { side };
            for ring in 0..(side+1)/2 {
                let lo = ring as i32;
                let hi = (side-1-ring) as i32;
                for y in lo..=hi {
                    for x in lo..=hi {
                        if x == lo || x == hi || y == lo || y == hi {
                            out.push([(2*x-side as i32+1)*s,2*y*s]);
                            if out.len() == n { return out; }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Rotate local slots into one of eight grid headings. Diagonal basis uses
/// integer vectors, intentionally increasing diagonal spacing to avoid overlap.
/// Heading [0,-1] means advancing north.
pub fn orient(slot: [i32;2], heading: [i32;2]) -> [i32;2] {
    let [mut dx,mut dy] = heading.map(i32::signum);
    if dx == 0 && dy == 0 { dx = 0; dy = -1; }
    [-dy*slot[0]-dx*slot[1], dx*slot[0]-dy*slot[1]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn all_formations_have_unique_slots() {
        for f in [Formation::Line,Formation::DoubleRank,Formation::Column,Formation::Wedge,Formation::Square,Formation::Loose] {
            for n in [0,1,2,3,7,50,256,500,4096] {
                let p = slots(f,n,1);
                assert_eq!(p.len(),n,"{:?} {}",f,n);
                assert_eq!(p.iter().collect::<HashSet<_>>().len(),n);
            }
        }
    }
    #[test]
    fn rotation_preserves_uniqueness() {
        let p = slots(Formation::DoubleRank,50,1);
        for dx in -1..=1 {
            for dy in -1..=1 {
                assert_eq!(p.iter().map(|&s|orient(s,[dx,dy])).collect::<HashSet<_>>().len(),p.len());
            }
        }
    }
    #[test]
    fn north_is_identity() { assert_eq!(orient([3,5],[0,-1]),[3,5]); }
}
