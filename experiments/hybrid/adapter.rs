
// HYBRID-TEST02: experimental flight on the existing footman sprite.
// Keep normal class, owner, HP, items, and selection; only the runtime layer changes.
fn hybrid_log(message: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("hybrid-test02.log") {
        let _ = writeln!(f, "{message}");
    }
}
fn hybrid_stop(sim: &mut Simulation, i: usize) {
    let a = &mut sim.gameplay.actors[i];
    halt(a);
    a.walk = None;
    a.transit = false;
    a.waiting_for = None;
    a.group = None;
    a.intent = None;
    a.queued.clear();
    a.move_target = None;
    a.automatic = false;
    a.resume = None;
    a.scan_due_ms = None;
    a.stance = 0;
    a.temporary_hold = false;
    sim.objects[i].order = OrderState::Idle;
}

fn hybrid_activate(sim: &mut Simulation, m: &mut MissionWorld, g: &MapGrid,
                   lib: &ObjectLibrary, i: usize) -> std::result::Result<(), String> {
    let o = &m.objects[i];
    hybrid_log(&format!("REQUEST tick={} id={} layer={} at={},{} moving={} walk={}",sim.ticks,o.id,lib.layer(o),o.x,o.y,movement::stepping(sim,i),sim.gameplay.actors[i].walk.is_some()));
    if o.hybrid_due.is_some() {
        return Err("Lot już aktywny".into());
    }
    if lib.layer(o) != 1 || movement::stepping(sim, i) {
        hybrid_log("REFUSED: wrong layer or step still moving");
        return Err("Zatrzymaj jednostkę na lądzie przed startem".into());
    }
    let cells = movement::cells_now(sim, m, g, lib);
    if !movement::block([o.x,o.y], footprint(lib,o)).all(|p| cells.free(0,p)) {
        hybrid_log("REFUSED: air occupied");
        return Err("Przestrzeń powietrzna zajęta".into());
    }
    hybrid_stop(sim,i);
    m.objects[i].hybrid_due = Some(sim.ticks.saturating_add(crate::hybrid_movement::DURATION_MS / TICK_MS));
    movement::refresh(sim,m,g,lib);
    hybrid_log(&format!("ACTIVE tick={} id={} layer={} due={:?}",sim.ticks,m.objects[i].id,lib.layer(&m.objects[i]),m.objects[i].hybrid_due));
    Ok(())
}

fn hybrid_expire(sim: &mut Simulation, m: &mut MissionWorld, g: &MapGrid, lib: &ObjectLibrary) {
    use crate::hybrid_movement::{landing, Landing};
    for i in 0..m.objects.len() {
        let Some(due) = m.objects[i].hybrid_due else { continue; };
        if !alive(&m.objects[i]) {
            m.objects[i].hybrid_due = None;
            continue;
        }
        if sim.ticks < due { continue; }
        let o = &m.objects[i];
        let at = [o.x,o.y];
        let size = footprint(lib,o);
        let cells = movement::cells_now(sim,m,g,lib);
        let bridges = bridge_cells(g,m,lib);
        let on_water = |p:[u16;2]| -> bool {
            let [x,y] = p.map(usize::from);
            if x >= g.side || y >= g.side { return true; }
            water_cell(g,p) && !bridges[y*g.side+x]
        };
        let over_water = on_water(at);
        let result = landing(at,g.side,over_water,|p| {
            movement::block(p,size).all(|q| {
                cells.free(1,q) && !on_water([q[0] as u16,q[1] as u16])
            })
        });
        hybrid_log(&format!("EXPIRE tick={} id={} at={:?} result={:?}",sim.ticks,m.objects[i].id,at,result));
        hybrid_stop(sim,i);
        match result {
            Landing::Land(p) => {
                position(&mut m.objects[i],p);
                m.objects[i].hybrid_due = None;
            }
            Landing::Drown | Landing::Blocked => {
                kill(sim,m,g,lib,i);
                m.objects[i].hybrid_due = None;
            }
        }
        // Each landing immediately reserves its ground cells for the next unit.
        movement::refresh(sim,m,g,lib);
    }
}

