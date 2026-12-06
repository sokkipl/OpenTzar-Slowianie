"""Install optional, research-gated formations for native AI land groups."""
import sys
from pathlib import Path

root = Path(sys.argv[1]) / 'src' / 'src' / 'gameplay'
tests = Path(__file__).with_name('formation_ai_tests.rs')

def edit(file, old, new):
    p = root / file
    s = p.read_text(encoding='utf-8')
    n = s.count(old)
    if n != 1:
        raise ValueError(f'{file}: expected one anchor, found {n}: {old[:120]}')
    p.write_text(s.replace(old, new, 1), encoding='utf-8', newline='\n')

g='ground_move.rs'
edit(g,'''    let _profile = pf_perf::assign();
    let cells = &sim.gameplay.pathing.cells;
    let target = click.map(i32::from);
    let units: Vec<_> = ids''','''    assign_at(sim, m, lib, ids, click, formation, false)
}

/// AI keeps its original approach through step 3. Only pre-plan exact
/// formation slots for its final advance, from the ground members that took
/// the native order. If the full shape cannot fit, use the native objective.
pub(super) fn assign_ai(
    sim: &Simulation, m: &MissionWorld, lib: &ObjectLibrary, catalog: &Catalog,
    members: &[usize], click: [u16; 2], owner: u8,
) -> BTreeMap<usize, [u16; 2]> {
    if !formation_unlocked(m, owner) {
        return BTreeMap::new();
    }
    let ids: Vec<_> = members.iter().copied().filter(|&i| {
        let o = &m.objects[i];
        o.owner == owner && ai_managed(sim,m,i) && formation_unit(o,lib)
            && ai_formation_member(&sim.gameplay.actors[i], click)
    }).collect();
    if ids.len() < 3 { return BTreeMap::new(); }
    let mounted = ids.iter().filter(|&&i| formation_mounted(&m.objects[i])).count();
    let ranged = ids.iter().filter(|&&i| {
        !formation_mounted(&m.objects[i]) && combat::max_range(m,catalog,i) != 0
    }).count();
    let kind = ai_shape(ids.len()-mounted-ranged, ranged, mounted);
    assign_at(sim, m, lib, &ids, click, Some((kind, catalog)), true).0.slots
}

fn ai_shape(melee: usize, ranged: usize, mounted: usize) -> Formation {
    match (melee, ranged, mounted) {
        (0, 0, _) => Formation::Wedge,
        (0, _, 0) => Formation::Loose,
        (0, _, _) | (_, 0, _) if mounted > 0 => Formation::Wings,
        (_, _, m) if m >= 2 => Formation::Combined,
        (_, _, 1) => Formation::Wings,
        _ => Formation::Line,
    }
}

fn ai_formation_member(actor: &Actor, target: [u16; 2]) -> bool {
    actor.move_target.is_none()
        && matches!(actor.intent, Some(Intent::Approach(ap)) if ap.step == 1 && ap.point == target)
}

fn assign_at(
    sim: &Simulation, m: &MissionWorld, lib: &ObjectLibrary, ids: &[usize],
    click: [u16; 2], formation: Option<(Formation, &Catalog)>, ai_advance: bool,
) -> (movement::Group, Option<FormationOutcome>) {
    let _profile = pf_perf::assign();
    let cells = &sim.gameplay.pathing.cells;
    let target = click.map(i32::from);
    let units: Vec<_> = ids''')
edit(g,'''            matches!(a.intent,Some(Intent::Move(p)) if p==click)
                && a.move_target.is_none()''','''            (if ai_advance { ai_formation_member(a, click) }
                else { matches!(a.intent,Some(Intent::Move(p)) if p==click) && a.move_target.is_none() })
'''.rstrip())
edit(g,'''    if assigned.is_empty() {
    // A selected unit already on one of the chosen cells can keep it.''','''    if ai_advance {
        // Do not cache movement prefixes from where units are now: the native
        // Approach moves them before they start using these endpoints.
        if outcome != Some(FormationOutcome::Fallback) {
            group.slots = assigned.into_iter().map(|(i, end)| (i, end.map(|x| x as u16))).collect();
        }
        return (group, outcome);
    }
    if assigned.is_empty() {
    // A selected unit already on one of the chosen cells can keep it.''')
edit('ai/war.rs','''        w.sim.gameplay.groups.insert(
            id,
            movement::Group {
                members,
                ..Default::default()
            },
        );''','''        let slots = ground_move::assign_ai(w.sim, w.m, w.lib, w.c, &members, target, k);
        w.sim.gameplay.groups.insert(
            id,
            movement::Group {
                members,
                slots,
                ..Default::default()
            },
        );''')
edit('movement.rs','''    if !matches!(a.intent,Some(Intent::Move(_))) || a.move_target.is_some(){return None;}
    sim.gameplay.groups.get(&a.group?)?.slots.get(&i).copied()
}''','''    let advance = matches!(a.intent, Some(Intent::Approach(ap)) if ap.step == 4)
        && super::formations_enabled();
    if !(matches!(a.intent,Some(Intent::Move(_))) || advance) || a.move_target.is_some(){return None;}
    sim.gameplay.groups.get(&a.group?)?.slots.get(&i).copied()
}''')
edit('movement.rs','''                    if !mv.used_alternative && let Some(Intent::Move(click)) = a.intent {''','''                    if matches!(a.intent, Some(Intent::Approach(ap)) if ap.step == 4) {
                        // A new obstruction can invalidate the saved slot.
                        // Retry the unchanged native Approach point, without
                        // replanning the formation or borrowing another unit's slot.
                        sim.gameplay.groups.get_mut(&group_id)?.slots.remove(&i);
                        a.movement = None;
                        a.goal = None;
                        a.path.clear();
                        a.waiting_for = None;
                        return None;
                    }
                    if !mv.used_alternative && let Some(Intent::Move(click)) = a.intent {''')

with (root / g).open('a', encoding='utf-8', newline='\n') as f:
    f.write('\n' + tests.read_text(encoding='utf-8'))
print('AI uses researched formations only on its native land group final advance.')
