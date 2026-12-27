use super::*;
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Salvo {
    tower: usize,
    id: u16,
    owner: u8,
    due: u64,
    used: Vec<usize>,
}

pub(super) fn active(class: usize) -> bool {
    class == 43 && artillery::enabled()
}
pub(super) fn start(s: &mut Simulation, m: &MissionWorld, i: usize, j: usize) {
    let a = &m.objects[i];
    s.gameplay.rocket_salvos.push(Salvo {
        tower: i,
        id: a.id,
        owner: a.owner,
        due: s.ticks + 5,
        used: vec![j],
    });
}
pub(super) fn tick(
    sim: &mut Simulation,
    m: &mut MissionWorld,
    g: &MapGrid,
    l: &ObjectLibrary,
    c: &Catalog,
) {
    if sim.gameplay.rocket_salvos.is_empty() {
        return;
    }
    if !artillery::enabled() {
        sim.gameplay.rocket_salvos.clear();
        return;
    }
    let mut queue = std::mem::take(&mut sim.gameplay.rocket_salvos);
    queue.retain_mut(|q| {
        let i = q.tower;
        let Some(a) = m.objects.get(i) else {
            return false;
        };
        if a.id != q.id
            || a.owner != q.owner
            || a.class != 43
            || !standing(m, i)
            || a.flags & FLAG_CONSTRUCTION != 0
            || sim.gameplay.actors.get(i).is_none_or(|a| a.hold_fire)
        {
            return false;
        }
        if sim.ticks < q.due {
            return true;
        }
        let max = combat::max_range(m, c, i);
        let target = (0..m.objects.len())
            .filter(|&j| {
                j != i
                    && standing(m, j)
                    && auto_hostile(sim, m, i, j)
                    && target_known(sim, m, a.owner, j)
                    && combat::can_attack(sim, m, l, c, i, j, true)
                    && movement::in_range(sim, m, l, i, j, max)
                    && !movement::in_range(sim, m, l, i, j, 2)
            })
            .min_by_key(|&j| {
                let b = &m.objects[j];
                (
                    q.used.iter().filter(|&&k| k == j).count(),
                    (a.x as i64 - b.x as i64).pow(2) + (a.y as i64 - b.y as i64).pow(2),
                    j,
                )
            });
        let Some(j) = target else { return false };
        blow(sim, m, g, l, c, i, j);
        q.used.push(j);
        q.due += 5;
        q.used.len() < 3
    });
    sim.gameplay.rocket_salvos = queue;
}
