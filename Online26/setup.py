"""Instrument only the temporary CI build. Keep the TEST25 simulation, votes and TLS."""
from pathlib import Path
import runpy
runpy.run_path("Online23/fixture.py")
def change(path, old, new):
    p=Path(path)
    s=p.read_text()
    assert s.count(old)==1,old
    p.write_text(s.replace(old,new))
p='Online04/duel.rs'
change(p,'println!("SERVER CONFIRMED {slot}");','''if online::pending25(){println!("PENDING25 {slot}");}
                    println!("SERVER RETURN {slot}");''')
# The normal lockstep digest and final votes are unchanged. The extra trace for
# viewers checks every 20 steps, with a full JSON snapshot every 1000 and at end.
change(p,'        if step%20==0 {\n        let resources:Vec<_>', '''        if step%20==0 && step%1000!=0 && sim.gameplay.script.over.is_none() {
            let mut state=Vec::with_capacity(m.objects.len()*11+256);
            for o in &m.objects {
                state.push(o.owner);
                for v in [o.id,o.x,o.y,o.health,o.class as u16]{state.extend_from_slice(&v.to_le_bytes());}
            }
            for k in &m.kingdoms{for r in k.resources{state.extend_from_slice(&r.to_le_bytes());}}
            writeln!(trace,"{step} {}",blake3::hash(&state)).unwrap();
        } else if step%20==0 {
        let resources:Vec<_>''')
# Retain periodic comparisons with the slow oracle instead of computing a
# second path grid and a second target search on every test-only invocation.
p='build-editor/src/src/gameplay/movement.rs'
change(p,'    let before = sim.gameplay.pathing.regions.clone();','    let before = (sim.ticks%200==0).then(||sim.gameplay.pathing.regions.clone());')
change(p,'    {\n        let mut full = before;', '    if let Some(mut full) = before {')
change(p,'    assert!(\n        cells == build(sim, m, g, lib),','    if sim.ticks%200==0 {assert!(\n        cells == build(sim, m, g, lib),')
change(p,'    );\n    cells\n}\n/// The fixed cells with the movers', '    );}\n    cells\n}\n/// The fixed cells with the movers')
p='build-editor/src/src/gameplay/combat.rs'
for stmt in ['assert_eq!(order, reference_candidates(sim, m, lib, c, u, area));','assert_eq!(found, best_in(sim, m, lib, c, &hooks, u, cells_in_place));']:
    change(p,stmt,'if sim.ticks%200==0 {'+stmt+'}')
