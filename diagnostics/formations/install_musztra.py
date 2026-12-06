"""Install Musztra gameplay/UI/research AI on exact TEST03 assembly."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/'src'/'src'
def edit(path, old, new):
    p=root/path
    s=p.read_text(encoding='utf-8')
    n=s.count(old)
    if n!=1:
        raise RuntimeError(f'{path}: {n} matches for {old[:120]!r}')
    p.write_text(s.replace(old,new,1),encoding='utf-8',newline='\n')

g='gameplay.rs'
edit(g,'/// Experimental player-only module; the classic movement toggle owns pathing.', '/// The optional formation module depends on the improved movement module.')
edit(g,'pub fn formation_unit(o: &MapObject, lib: &ObjectLibrary) -> bool {','''pub const FORMATION_DRILL: &str = "ot_formation_drill";
pub const FORMATION_DRILL_GOLD: u32 = 1000;
const FORMATION_DRILL_MS: u64 = 30_000;

pub fn formation_drill_label() -> &'static str {
    if crate::lang::current() == crate::lang::Language::Polish { "Musztra" } else { "Drill" }
}

fn knows_drill(m: &MissionWorld, owner: u8) -> bool {
    researches(m, owner).iter().any(|r| r.eq_ignore_ascii_case(FORMATION_DRILL))
}
pub fn formation_unlocked(m: &MissionWorld, owner: u8) -> bool {
    formations_enabled() && knows_drill(m, owner)
}

fn drill_guild(m: &MissionWorld, o: &MapObject, enabled: bool) -> bool {
    enabled && o.class == class::ACADEMY && alive(o) && o.flags & (FLAG_CONSTRUCTION | FLAG_DYING) == 0
        && m.kingdoms.get(o.owner.wrapping_sub(1) as usize).is_some_and(|k| k.active)
        && m.rules.get(o.owner.wrapping_sub(1) as usize).is_some_and(|r|
            (m.cheats.no_tech || !forbidden(r, FORMATION_DRILL)) && !knows_drill(m, o.owner))
}

fn drill_pending(sim: &Simulation, m: &MissionWorld, owner: u8) -> bool {
    m.objects.iter().zip(&sim.gameplay.actors).any(|(o,a)| o.owner == owner && alive(o)
        && a.jobs.iter().any(|job| matches!(&job.kind, JobKind::Research(n) if n == FORMATION_DRILL)))
}

pub fn formation_drill_offer(sim: &Simulation, m: &MissionWorld, i: usize) -> bool {
    m.objects.get(i).is_some_and(|o| drill_guild(m, o, formations_enabled())
        && !drill_pending(sim, m, o.owner)
        && sim.gameplay.actors.get(i).is_some_and(|a| a.jobs.is_empty()))
}

fn start_drill(sim: &mut Simulation, m: &mut MissionWorld, c: &Catalog, i: usize, enabled: bool)
    -> std::result::Result<(), String>
{
    let Some(o) = m.objects.get(i).filter(|o| drill_guild(m, o, enabled)) else {
        return Err(formation_drill_label().to_owned());
    };
    let owner = o.owner;
    if drill_pending(sim, m, owner) || !sim.gameplay.actors.get(i).is_some_and(|a| a.jobs.is_empty()) {
        return Err(formation_drill_label().to_owned());
    }
    let paid = [FORMATION_DRILL_GOLD, 0, 0, 0];
    debit(c, m, owner, paid)?;
    let a = &mut sim.gameplay.actors[i];
    a.jobs.push_back(Job {
        kind: JobKind::Research(FORMATION_DRILL.into()), paid,
        remaining: FORMATION_DRILL_MS, total: FORMATION_DRILL_MS, due_ms: None, waiting: false,
    });
    a.production_blocked = None;
    start_step(sim, i);
    Ok(())
}

pub fn formation_unit(o: &MapObject, lib: &ObjectLibrary) -> bool {''')
edit(g,'''        let civ = civ_section(o.civilization);
        let mut s = self''','''        if name == FORMATION_DRILL {
            return Stats {cost: [FORMATION_DRILL_GOLD, 0, 0, 0], time_ms: FORMATION_DRILL_MS, ..Stats::default()};
        }
        let civ = civ_section(o.civilization);
        let mut s = self''')
edit(g,'''    if req.order == "leave" {''','''    if req.order == FORMATION_DRILL {
        let i = req.selected.iter().copied().find(|&i| m.objects.get(i).is_some_and(|o|
            o.owner == m.player() && m.commands_at(i) && formation_drill_offer(sim, m, i)))
            .ok_or_else(|| if crate::lang::current() == crate::lang::Language::Polish {
                "Musztra jest dostępna w wolnej Gildii Wojowników po włączeniu moda".to_owned()
            } else { "Drill requires an idle Warriors’ Guild and the enabled mod".to_owned() })?;
        start_drill(sim, m, c, i, formations_enabled())?;
        return Ok(formation_drill_label().into());
    }
    if req.order == "leave" {''')
edit(g,'''            let formation = if !script && formations_enabled() && (contextual || action == "move") {''','''            let formation = if !script && formation_unlocked(m, m.player())
                && movers.iter().all(|&i| formation_unlocked(m, m.objects[i].owner))
                && (contextual || action == "move") {''')
edit(g,'''    // 0x41eed0 → 0x4d33d0: every completion runs the handler again, so a''','''    // Drill unlocks orders; it has no stat or repeated-completion bonus.
    if name.eq_ignore_ascii_case(FORMATION_DRILL) {
        if !rules.initial_researches.iter().any(|r| r.eq_ignore_ascii_case(FORMATION_DRILL)) {
            rules.initial_researches.push(FORMATION_DRILL.into());
        }
        return;
    }
    // 0x41eed0 → 0x4d33d0: every completion runs the handler again, so a''')
ai='gameplay/ai/think.rs'
edit(ai,'''        p.look(&mut w, k, &others);
        if let Some(slot)''','''        p.look(&mut w, k, &others);
        // Keep native economic priorities: only after its ordinary look,
        // with a finished idle guild and enough gold. Economy-off AIs
        // (e.g. scripted scenarios) are not forced to spend.
        if p.mode & 1 != 0 && formations_enabled() && !knows_drill(w.m, k)
            && stock(w.m, k)[0] >= FORMATION_DRILL_GOLD && !drill_pending(w.sim, w.m, k)
            && let Some(i) = w.m.objects.iter().enumerate().find_map(|(i,o)|
                (o.owner == k && o.flags & FLAG_STORY == 0 && drill_guild(w.m,o,true)
                    && w.sim.gameplay.actors.get(i).is_some_and(|a| a.jobs.is_empty())).then_some(i))
        {
            let _ = start_drill(w.sim, w.m, w.c, i, true);
        }
        if let Some(slot)''')
h='hud.rs'
edit(h,'''    if crate::gameplay::formations_enabled() && state.command_menu.is_none() {''','''    if crate::gameplay::formation_unlocked(mission, mission.player()) && state.command_menu.is_none() {''')
edit(h,'''                mission.commands_at(i) && crate::gameplay::formation_unit(o, library))''','''                mission.commands_at(i) && crate::gameplay::formation_unlocked(mission, o.owner)
                    && crate::gameplay::formation_unit(o, library))''')
anchor='            ("ot_formations", &include_bytes!("gameplay/formation_art/menu.png")[..]),'
edit(h,anchor,anchor+'\n            (crate::gameplay::FORMATION_DRILL, &include_bytes!("gameplay/formation_art/menu.png")[..]),')
edit(h,'''                    (name.clone(), locale.label("orders_names", name))''','''                    (name.clone(), if name == crate::gameplay::FORMATION_DRILL {
                        crate::gameplay::formation_drill_label().into()
                    } else { locale.label("orders_names", name) })''')
edit(h,'''                        locale.label("orders_names", name)
                    }''','''                        if name == crate::gameplay::FORMATION_DRILL {
                            crate::gameplay::formation_drill_label().into()
                        } else { locale.label("orders_names", name) }
                    }''')
edit(h,'''        let name = crate::chram::label(&job.order).filter(|_| civ_code == crate::world::SLAVS)
            .map(str::to_owned).unwrap_or_else(|| locale.label("orders_names",&job.order));''','''        let name = if job.order == crate::gameplay::FORMATION_DRILL {
            crate::gameplay::formation_drill_label().to_owned()
        } else {
            crate::chram::label(&job.order).filter(|_| civ_code == crate::world::SLAVS)
                .map(str::to_owned).unwrap_or_else(|| locale.label("orders_names",&job.order))
        };''')
edit(h,'''    if formations {
        let label = if polish { "Szyki" } else { "Formations" };''','''    if state.command_menu.is_none()
        && let [i] = state.selected[..]
        && mission.objects[i].owner == mission.player()
        && mission.simulation.as_ref().is_some_and(|sim| crate::gameplay::formation_drill_offer(sim, mission, i))
    {
        let mut drill = formation_command(crate::gameplay::FORMATION_DRILL, crate::gameplay::formation_drill_label().into(), 0);
        let gold = crate::gameplay::FORMATION_DRILL_GOLD;
        drill.cost = Some(format!("{}: {gold}", if polish { "Złoto" } else { "Gold" }));
        if crate::gameplay::stock(mission, mission.player())[0] < gold {
            drill.unavailable = Some(if polish { "Za mało złota" } else { "Not enough gold" }.into());
        }
        result.insert(0, drill);
    }
    if formations {
        let label = if polish { "Szyki" } else { "Formations" };''')
# The Slavic busy branch returns earlier and normally shows only Stop.
edit(h,'''        result.push(cancel);
        return result;''','''        if matches!(&job.kind, crate::gameplay::JobKind::Research(n) if n == crate::gameplay::FORMATION_DRILL) {
            let progress = (job.total - job.remaining) * 100 / job.total.max(1);
            result.push(formation_command("active/ot_formation_drill",
                format!("{} · {progress}%", crate::gameplay::formation_drill_label()), 0));
        }
        result.push(cancel);
        return result;''')
p=root/g
with p.open('a', encoding='utf-8') as f:
    f.write('\n#[cfg(test)]\n#[path = "gameplay/formation_drill_tests.rs"]\nmod formation_drill_tests;\n')
from shutil import copyfile
copyfile(Path(__file__).with_name('formation_drill_tests.rs'), root/'gameplay'/'formation_drill_tests.rs')
print('Installed research, player unlock, automated AI research, and research UI.')
