//! HYBRID-TEST01: deterministic forced landing policy, independent of engine.
pub const DURATION_MS: u64 = 30_000;
pub const LANDING_RADIUS: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    Land([u16; 2]),
    Drown,
    Blocked,
}

/// Water at the expiry position is fatal, even if a shore is nearby.
/// Search concentric Chebyshev rings; tie-break by row then column.
/// The caller checks the whole footprint against current ground collisions.
pub fn landing(
    at: [u16; 2], side: usize, over_water: bool,
    mut free: impl FnMut([u16; 2]) -> bool,
) -> Landing {
    if over_water { return Landing::Drown; }
    for radius in 0..=LANDING_RADIUS {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs().max(dy.abs()) != radius { continue; }
                let x = i32::from(at[0]) + dx;
                let y = i32::from(at[1]) + dy;
                if x < 0 || y < 0 || x as usize >= side || y as usize >= side
                    || x > u16::MAX as i32 || y > u16::MAX as i32 { continue; }
                let p = [x as u16, y as u16];
                if free(p) { return Landing::Land(p); }
            }
        }
    }
    Landing::Blocked
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn land_here() {
        assert_eq!(landing([5,5], 16, false, |_| true), Landing::Land([5,5]));
    }
    #[test] fn never_search_when_over_water() {
        assert_eq!(landing([5,5], 16, true, |_| panic!("no rescue")), Landing::Drown);
    }
    #[test] fn nearer_wins() {
        assert_eq!(landing([5,5], 16, false, |p| p == [10,5] || p == [5,7]), Landing::Land([5,7]));
    }
    #[test] fn exactly_five() {
        assert_eq!(landing([6,6], 16, false, |p| p == [11,11]), Landing::Land([11,11]));
    }
    #[test] fn beyond_five_is_fatal() {
        assert_eq!(landing([6,6], 16, false, |p| p == [12,6]), Landing::Blocked);
    }
    #[test] fn no_landing() {
        assert_eq!(landing([6,6], 16, false, |_| false), Landing::Blocked);
    }
    #[test] fn map_edge() {
        assert_eq!(landing([0,0], 4, false, |p| { assert!(p[0] < 4 && p[1] < 4); p == [1,0] }), Landing::Land([1,0]));
    }
    #[test] fn deterministic_tie() {
        assert_eq!(landing([5,5], 16, false, |p| p == [4,4] || p == [6,4]), Landing::Land([4,4]));
    }
}
