// Optional European/Arab cannon tower. The Slavic Great Keep shares class 42.
use super::*;

pub(super) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("OT_ARTILLERY").as_deref() == Ok("1"))
}
pub(super) fn active(o: &MapObject) -> bool {
    o.class == 42 && !great_tower(o) && enabled()
}
fn lead(range: u32, step_ms: u32, pixel_distance: u32) -> i32 {
    let cap = match range {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    };
    if step_ms == 0 {
        return 0;
    }
    // Intercept along the current step. A round moves 250 px/sec.
    let speed = 250 * step_ms as u64 + 1000;
    ((pixel_distance as u64 * 1000 + 16 * speed) / (32 * speed)).min(cap) as i32
}
pub(super) fn predict(
    s: &Simulation,
    m: &MissionWorld,
    g: &MapGrid,
    j: usize,
    start: [i32; 2],
    end: [i32; 2],
) -> [i32; 2] {
    let Some(w) = &s.gameplay.actors[j].walk else {
        return [0, 0];
    };
    if w.jump != 0 || w.due_ms <= s.ticks * TICK_MS {
        return [0, 0];
    }
    let o = &m.objects[j];
    let (dx, dy) = (o.x as i32 - w.from[0] as i32, o.y as i32 - w.from[1] as i32);
    if dx.abs() > 1 || dy.abs() > 1 {
        return [0, 0];
    }
    let d = (end[0] - start[0]).unsigned_abs();
    let e = (end[1] - start[1]).unsigned_abs();
    let pixels = ((d as u64).pow(2) + (e as u64).pow(2)).isqrt() as u32;
    let n = lead((pixels / 32).saturating_sub(2), w.step_ms, pixels);
    let delta = [dx * n, dy * n];
    if [o.x as i32 + delta[0], o.y as i32 + delta[1]]
        .iter()
        .any(|&v| v < 0 || v >= g.side as i32)
    {
        return [0, 0];
    }
    delta
}

const LIFE: u64 = 4000 / TICK_MS;
pub(super) fn burn(
    s: &mut Simulation,
    m: &mut MissionWorld,
    g: &MapGrid,
    l: &ObjectLibrary,
    c: &Catalog,
) {
    if s.gameplay.artillery_fires.is_empty() {
        return;
    }
    if !enabled() {
        s.gameplay.artillery_fires.clear();
        return;
    }
    let now = s.ticks;
    s.gameplay
        .artillery_fires
        .retain(|&(_, _, _, until)| now < until);
    if s.gameplay.artillery_fires.is_empty() {
        return;
    }
    // Only check units near a live crater. One cooldown per victim across all towers.
    let mut hits = Vec::new();
    for (j, o) in m.objects.iter().enumerate() {
        if !standing(m, j)
            || s.objects[j].holder.is_some()
            || s.gameplay.actors[j].artillery_until > now
        {
            continue;
        }
        for &(at, owner, source, _) in &s.gameplay.artillery_fires {
            if at[0] < o.x || at[1] < o.y || at[0] - o.x > 3 || at[1] - o.y > 3 {
                continue;
            }
            if !crate::selection::unit(o)
                || l.layer(o) != 1
                || !enemy(m, owner, side(s, m, j))
                || side(s, m, j) == 0
            {
                continue;
            }
            if distance_to_area(at, [o.x, o.y], footprint(l, o)) == 0 {
                hits.push((j, source, owner));
                break;
            }
        }
    }
    for (j, source, owner) in hits {
        if !standing(m, j) {
            continue;
        }
        s.gameplay.actors[j].artillery_until = now + LIFE;
        let from = Some(source).filter(|&i| {
            m.objects
                .get(i)
                .is_some_and(|o| active(o) && o.owner == owner)
        });
        apply_hit_inner(s, m, g, l, c, j, 10, 3, from, false, false);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn artillery_lead_and_scope() {
        assert_eq!(
            [
                lead(10, 20, 400),
                lead(6, 20, 272),
                lead(3, 20, 176),
                lead(9, 0, 368)
            ],
            [2, 1, 0, 0]
        );
        assert_eq!(lead(10, 100, 400), 0);
        assert_eq!(
            enabled(),
            std::env::var("OT_ARTILLERY").as_deref() == Ok("1")
        );
        let mut o = MapObject::default();
        o.class = 42;
        o.civilization = 1;
        assert_eq!(active(&o), enabled());
        o.civilization = world::SLAVS;
        assert!(!active(&o));
        o.civilization = 1;
        o.class = 43;
        assert!(!active(&o));
        let a: Actor = serde_json::from_str("{}").unwrap();
        assert_eq!(a.artillery_until, 0);
    }
}

#[test]
#[ignore = "Requires original Tzar archives"]
fn artillery_ground_and_reload() {
    let (c, l, mut m, mut g, mut s) = super::tests::setup(1);
    m.game_rules.no_fog = true;
    let tower = new_unit(&mut s, &mut m, &l, 42, 1, 1, [30, 30]).unwrap();
    m.objects[tower].flags &= !FLAG_CONSTRUCTION;
    let j = new_unit(&mut s, &mut m, &l, class::FOOTMAN, 2, 1, [30, 39]).unwrap();
    let ally = new_unit(&mut s, &mut m, &l, class::FOOTMAN, 1, 1, [30, 40]).unwrap();
    let on = enabled();
    assert_eq!(combat::max_range(&m, &c, tower), if on { 11 } else { 10 });
    s.ticks = 1;
    attack(&mut s, &mut m, &g, &l, &c, tower, j);
    let p = &s.gameplay.projectiles[0];
    assert_eq!(
        (p.amount, p.splash, p.artillery_owner),
        (40, if on { 22 } else { 20 }, on.then_some(1))
    );
    s.ticks = 54;
    attack(&mut s, &mut m, &g, &l, &c, tower, j);
    assert_eq!(s.gameplay.projectiles.len(), 1);
    s.ticks = 55;
    attack(&mut s, &mut m, &g, &l, &c, tower, j);
    assert_eq!(s.gameplay.projectiles.len(), if on { 2 } else { 1 });
    s.gameplay.projectiles.clear();
    let expires = s.ticks + 80;
    s.gameplay.artillery_fires = vec![
        ([30, 39], 1, tower, expires),
        ([30, 39], 1, tower, expires),
        ([30, 40], 1, tower, expires),
    ];
    for _ in 0..81 {
        burn(&mut s, &mut m, &g, &l, &c);
        assert_eq!(m.objects[j].health, if on { 55 } else { 65 });
        assert_eq!(m.objects[ally].health, 65);
        s.ticks += 1;
    }
    assert!(s.gameplay.artillery_fires.is_empty());
}
