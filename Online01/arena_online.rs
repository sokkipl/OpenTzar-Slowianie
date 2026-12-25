// Experimental server-side adapter for WMP 1.7.6. Compiled into retzar-arena only.
#[derive(serde::Deserialize)]
struct OnlineOrder {
    slot: u8,
    units: Vec<usize>,
    action: String,
    x: u16,
    y: u16,
    target: Option<usize>,
}

fn online_test(seed: u64, count: usize) -> Result<()> {
    use std::io::BufRead;
    if !matches!(count, 2 | 4 | 6 | 8) { return Err("unsupported player count".into()); }
    let source = std::env::var_os("OT_ASSETS").map(PathBuf::from).unwrap_or_else(root);
    let assets = GameAssets::open(&source)?;
    let c = Catalog::load(&assets)?;
    let selection = Selection::Random { side: 128, seed };
    let team = |slot: u8| 1 + u8::from(slot > (count / 2) as u8);
    let setup = GameSetup {
        players: Some(count), human: Some(0),
        kingdoms: (0..count).map(|record| retzar::world::KingdomChoice {
            record, color: record as u8 + 1, team: team(record as u8 + 1),
            ..Default::default()
        }).collect(),
        ..Default::default()
    };
    let opened = game::open(&assets, &selection, None, Some(&setup))?;
    let lib = ObjectLibrary::load(&assets, &opened.biome)?;
    let climate = Climate::load(&assets, &opened.biome)?;
    let mut m = opened.mission;
    let mut grid = opened.grid;
    if grid.side != 128 || m.active_kingdoms().count() != count {
        return Err("unexpected map size or kingdom count".into());
    }
    m.game_rules.no_fog = true;
    game::start_with_assets(&assets, &mut m, &grid, &lib, &opened.biome, &selection, Some(&setup), climate)?;
    let mut sim = m.simulation.take().ok_or("simulation unavailable")?;
    let _ = gameplay::ai::command(&mut sim, &m, 1, "off");
    let active = |o: &retzar::world::MapObject| o.owner > 0 && o.owner as usize <= count
        && o.health > 0 && o.flags & (retzar::world::FLAG_DEAD | retzar::world::FLAG_INACTIVE) == 0;
    let mut out = std::io::stdout().lock();
    writeln!(out,"READY")?;
    out.flush()?;
    for line in std::io::stdin().lock().lines() {
        let orders: Vec<OnlineOrder> = serde_json::from_str(&line?)?;
        for cmd in orders {
            if cmd.slot == 0 || cmd.slot as usize > count || cmd.units.is_empty() || cmd.units.len() > 64
                || !matches!(cmd.action.as_str(), "move" | "attack" | "stop")
                || cmd.x >= 128 || cmd.y >= 128 { continue; }
            let ids: Vec<_> = cmd.units.into_iter().filter(|&i| m.objects.get(i).is_some_and(|o|
                 active(o) && o.owner == cmd.slot && retzar::selection::unit(o))).collect();
            if ids.is_empty() { continue; }
            let mut req = gameplay::Request::command(cmd.action.as_str(), ids);
            if cmd.action == "move" { req.cell = Some([cmd.x, cmd.y]); }
            if cmd.action == "attack" {
                let Some(i) = cmd.target else { continue };
                let Some(o) = m.objects.get(i) else { continue };
                if !active(o) || team(o.owner) == team(cmd.slot) { continue; }
                req.target = Some(i);
                req.cell = Some([o.x, o.y]);
            }
            // MissionWorld::player() selects the first active non-computer kingdom.
            // Override only for the synchronous issue call, never for advance().
            let flags: Vec<_> = m.kingdoms.iter().map(|k| k.computer).collect();
            for (j,k) in m.kingdoms.iter_mut().enumerate() { k.computer = j+1 != cmd.slot as usize; }
            if m.player() == cmd.slot {
                let _ = gameplay::issue(&mut sim, &mut m, &grid, &lib, &c, &req);
            }
            for (k,flag) in m.kingdoms.iter_mut().zip(flags) { k.computer = flag; }
        }
        if sim.gameplay.script.modal {
            if sim.gameplay.script.conversation.is_some() {
                gameplay::answer(&mut sim, &mut m, &grid, &lib, &c, 0);
            } else { gameplay::close_window(&mut sim, &mut m); }
        }
        sim.gameplay.script.outbox.0.clear();
        gameplay::advance(&mut sim, &mut m, &mut grid, &lib, &c, Duration::from_millis(50), 10, true);
        sim.sounds.clear();
        sim.flashes.clear();
        sim.bolts.clear();
        let mut sides = [false;2];
        let mut units = Vec::new();
        for (i,o) in m.objects.iter().enumerate() {
            if active(o) && (retzar::selection::unit(o) || o.building()) {
                sides[team(o.owner) as usize - 1] = true;
                units.push((i,o.owner,o.x,o.y,o.health,o.building()));
            }
        }
        let winner = match sides { [true,false] => 1, [false,true] => 2, _ => 0 };
        serde_json::to_writer(&mut out,&serde_json::json!({"units":units,"winner":winner}))?;
        writeln!(out)?;
        out.flush()?;
    }
    Ok(())
}
