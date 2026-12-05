"""Install read-only trace hooks on the assembled, pinned TEST03 engine."""
import os
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1]) / 'src' / 'src'
here = Path(__file__).parent
def edit(s, old, new):
    n = s.count(old)
    if n != 1:
        raise RuntimeError(f'Expected unique anchor, got {n}: {old[:120]}')
    return s.replace(old, new, 1)
def transform(path, fn):
    with open(path, encoding='utf-8', newline='') as f:
        raw = f.read()
    s = raw.replace('\r\n', '\n')
    new = fn(s)
    with open(path, 'w', encoding='utf-8', newline='') as f:
        f.write(new.replace('\n','\r\n') if '\r\n' in raw else new)

def gameplay(s):
    anchor = '    if accepted == 0 {\n        Err(failure.unwrap_or_else(|| "Ordine non disponibile".into()))'
    s = edit(s, anchor, '''    if !script && !req.append && req.target.is_none()
        && (contextual || action == "move") && let Some(click) = req.cell
        && std::env::var_os("OT_PF_DIAG_LOG").is_some()
    {
        let ids: Vec<_> = req.selected.iter().filter_map(|&i| m.objects.get(i).map(|o| (i, o.id))).collect();
        pf_diag::start(sim.ticks, click, &ids, req.selected.len(), accepted, &req.order);
        for (i, id) in ids {
            let o = &m.objects[i];
            let actor = &sim.gameplay.actors[i];
            let group = actor.group.and_then(|g| sim.gameplay.groups.get(&g));
            let slot = group.and_then(|g| g.slots.get(&i));
            let prefix = group.and_then(|g| g.approaches.get(&i));
            pf_diag::event(sim.ticks, i, id, "UNIT", format_args!(
                "start={:?} accepted_for_processing={} move_matches_click={} group={:?} slot={slot:?}",
                [o.x, o.y], selected.contains(&i), matches!(actor.intent, Some(Intent::Move(p)) if p == click), actor.group
            ));
            pf_diag::route(sim.ticks, i, id, "PREFIX", [o.x, o.y],
                [i32::from(click[0]), i32::from(click[1]), i32::from(click[0]), i32::from(click[1])],
                false, prefix);
        }
    }
''' + anchor)
    return s + '\nmod pf_diag;\n'

def movement(s):
    a = s.index('fn request(')
    b = s.index('fn search_from(', a)
    part = s[a:b]
    part = edit(part,
        '        return super::ground_move::route(&sim.gameplay.pathing.cells, at([o.x,o.y]), at(slot), repath);',
        '''        let chosen = super::ground_move::route(&sim.gameplay.pathing.cells, at([o.x,o.y]), at(slot), repath);
        pf_diag::route(sim.ticks, i, o.id, "SLOT_ROUTE", [o.x,o.y], rect, repath, chosen.as_ref());
        return chosen;''')
    part = edit(part, '        return Some(preferred);', '''        pf_diag::route(sim.ticks, i, o.id, "WALL_ROUTE", [o.x,o.y], rect, repath, Some(&preferred));
        return Some(preferred);''')
    part = edit(part, '    path.map(VecDeque::from)\n}', '''    let chosen = path.map(VecDeque::from);
    pf_diag::route(sim.ticks, i, o.id, "NATIVE_ROUTE", [o.x,o.y], rect, repath, chosen.as_ref());
    chosen
}''')
    s = s[:a]+part+s[b:]
    a = s.index('fn begin(')
    b = s.index('\nfn step(', a)
    part = s[a:b]
    part = edit(part, '    if point_slot(sim, i).is_some() && let Some(j) = queued_member(sim, m, i, next) {',
        '''    pf_diag::event(sim.ticks, i, m.objects[i].id, "BLOCKED_STEP", format_args!(
        "here={here:?} next={next:?} flags={:?} wall={} occupied={} transit={} slot={:?}",
        cells.inside(at(next)).then(|| cells.at(at(next))),
        cells.inside(at(next)) && cells.at(at(next)) & WALL != 0,
        cells.inside(at(next)) && cells.at(at(next)) & OCCUPIED[layer] != 0,
        cells.inside(at(next)) && cells.at(at(next)) & TRANSIT[layer] != 0, point_slot(sim, i)));
    if point_slot(sim, i).is_some() && let Some(j) = queued_member(sim, m, i, next) {''')
    part = edit(part, '            return Begin::Wait;', '''            pf_diag::event(sim.ticks, i, m.objects[i].id, "WAIT_GROUP",
                format_args!("next={next:?} blocker={}", m.objects[j].id));
            return Begin::Wait;''')
    part = edit(part, '        return Begin::Wait;\n    }\n    // Head on', '''        pf_diag::event(sim.ticks, i, m.objects[i].id, "WAIT_TRANSIT",
            format_args!("next={next:?} blocker={}", m.objects[k].id));
        return Begin::Wait;
    }
    // Head on''')
    s = s[:a]+part+s[b:]
    a = s.index('\nfn step(')
    i = s.index('    let here = [m.objects[i].x, m.objects[i].y];', a)
    j = i + len('    let here = [m.objects[i].x, m.objects[i].y];')
    s = s[:j]+'''
    pf_diag::event(sim.ticks, i, m.objects[i].id, "STEP",
        format_args!("here={here:?} next={next:?}"));'''+s[j:]
    s = edit(s, '                let a = &mut sim.gameplay.actors[i];\n                a.path = path;\n                if let Some(rect) = point {',
        '''                pf_diag::route(sim.ticks, i, m.objects[i].id, "GROUP_ROUTE", here,
                    point.unwrap_or(mv.rect), false, Some(&path));
                let a = &mut sim.gameplay.actors[i];
                a.path = path;
                if let Some(rect) = point {''')
    s = edit(s, '                    if moving_neighbour && mv.congestion_retries < 6 {',
        '''                    if moving_neighbour && mv.congestion_retries < 6 {
                        pf_diag::event(sim.ticks, i, m.objects[i].id, "RETRY_CONGESTION",
                            format_args!("here={here:?} slot={slot:?} attempt={}", mv.congestion_retries + 1));''')
    s = edit(s, '                            sim.gameplay.groups.get_mut(&group_id)?.slots.insert(i, new_slot);',
        '''                            pf_diag::event(sim.ticks, i, m.objects[i].id, "ALT_SLOT",
                                format_args!("here={here:?} old={slot:?} new={new_slot:?} len={}", path.len()));
                            sim.gameplay.groups.get_mut(&group_id)?.slots.insert(i, new_slot);''')
    s = edit(s, '                let a = &mut sim.gameplay.actors[i];\n                a.path.clear();\n                a.waiting_for = None;\n                if done {',
        '''                pf_diag::event(sim.ticks, i, m.objects[i].id, "END",
                    format_args!("at={:?} success={done} slot={:?}", [m.objects[i].x,m.objects[i].y], point_slot(sim,i)));
                let a = &mut sim.gameplay.actors[i];
                a.path.clear();
                a.waiting_for = None;
                if done {''')
    return s

transform(root/'gameplay.rs', gameplay)
transform(root/'gameplay'/'movement.rs', movement)
shutil.copyfile(here/'pf_diag.rs', root/'gameplay'/'pf_diag.rs')
print('Pathfinding trace installed: gameplay hooks, original routing unchanged')
