"""Enable clearance preference in AI movement without changing objectives."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/'src/src/gameplay/movement.rs'
s=p.read_text(encoding='utf-8')
def replace(old,new):
    global s
    if s.count(old)!=1:
        raise SystemExit(f'Expected one hook, found {s.count(old)}: {old[:120]}')
    s=s.replace(old,new,1)

replace('fn request(\n','''// Do not change AI targeting, siege, scripted actors or destination. Improve
// the route to the exact endpoint selected by the native planner, if complete.
fn ai_march_route(
    sim: &Simulation, m: &MissionWorld, lib: &ObjectLibrary, i: usize,
    q: &pathing::Query, path: &[[u16; 2]],
) -> Option<VecDeque<[u16; 2]>> {
    if !pf_mod::enabled() || q.cost != pathing::Cost::Land
        || !super::ai_managed(sim,m,i)
        || sim.gameplay.actors[i].move_target.is_some()
        || !matches!(&sim.gameplay.actors[i].intent,
          Some(Intent::Move(_)) | Some(Intent::Approach(super::ai::war::Approach { step: 2 | 4, .. })))
        || m.objects[i].class == class::NINJA || footprint(lib,&m.objects[i]) != [1,1]
    { return None; }
    let end = at(*path.last()?);
    if !pathing::arrives(sim.gameplay.pathing.cells.side,q,end) { return None; }
    super::ground_move::prefer_clearance_route(
        &sim.gameplay.pathing.cells, q.start, end, q.repath, path)
}
fn request(
''')
replace('''        return super::ai::breach::path(sim, m, lib, i, &q, path).map(VecDeque::from);''','''        let n = sim.gameplay.ai.breaches.len();
        let chosen = super::ai::breach::path(sim, m, lib, i, &q, path);
        if sim.gameplay.ai.breaches.len() == n
            && let Some(preferred) = chosen.as_deref().and_then(|path| ai_march_route(sim,m,lib,i,&q,path))
        { return Some(preferred); }
        return chosen.map(VecDeque::from);''')
replace('''            let path = search_from(sim, lib, o, centre, grown, 0, false)?;
            if path.is_empty() {''','''            let mut path = search_from(sim, lib, o, centre, grown, 0, false)?;
            if target.is_none() && pf_mod::enabled() {
                let q = query(lib, o, centre, grown, 0, false);
                if let Some(improved) = ai_march_route(sim,m,lib,i,&q,path.make_contiguous()) {
                    path = improved;
                }
            }
            if path.is_empty() {''')
p.write_text(s,encoding='utf-8')
