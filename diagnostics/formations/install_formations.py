"""Install the optional formation HUD and point-order planner on WMP-1.2 sources."""
from pathlib import Path
import shutil
import sys
root = Path(sys.argv[1]) / 'src' / 'src'
here = Path(__file__).parent

def edit(path, old, new):
    p = root / path
    text = p.read_text(encoding="utf-8")
    n = text.count(old)
    if n != 1:
        raise RuntimeError(f'{path}: expected one anchor, found {n}: {old[:120]}')
    p.write_text(text.replace(old, new, 1), encoding="utf-8", newline="\n")

g='gameplay.rs'
edit(g,'mod pf_mod;', '''mod pf_mod;
mod formations;
pub use formations::Formation;

/// Experimental player-only module; the classic movement toggle owns pathing.
pub fn formations_enabled() -> bool {
    pf_mod::enabled() && formations::requested()
}

pub fn formation_unit(o: &MapObject, lib: &ObjectLibrary) -> bool {
    mobile(o) && alive(o) && o.class != class::NINJA
        && lib.layer(o) == 1 && footprint(lib, o) == [1, 1]
}''')
edit(g,'    pub cheat: Option<cheats::Cheat>,','    pub cheat: Option<cheats::Cheat>,\n    pub formation: Option<Formation>,')
edit(g,'    // 0x4518f0: units ordered together share their paths as a group.','''    let mut formation_notice = None;
    // 0x4518f0: units ordered together share their paths as a group.''')
edit(g,'            ground_move::assign(sim, m, lib, &movers, p)','''            let formation = if !script && formations_enabled() && (contextual || action == "move") {
                req.formation.map(|kind| (kind, c))
            } else {
                None
            };
            let (group, outcome) = ground_move::assign(sim, m, lib, &movers, p, formation);
            formation_notice = outcome;
            group''')
edit(g,'        Ok(failure.map_or("Ordine impartito".into(), |e| {','''        let polish = crate::lang::current() == crate::lang::Language::Polish;
        let message = match (formation_notice, polish) {
            (Some(ground_move::FormationOutcome::OpenTurtle), true) => "Żółw niepełny: za mało jednostek do osłony",
            (Some(ground_move::FormationOutcome::OpenTurtle), false) => "Open turtle: not enough melee units to cover the perimeter",
            (Some(ground_move::FormationOutcome::Fallback), true) => "Nie można ustawić szyku: zwykły ruch",
            (Some(ground_move::FormationOutcome::Fallback), false) => "Formation unavailable: normal movement",
            _ => "Ordine impartito",
        };
        Ok(failure.map_or(message.into(), |e| {''')

p='gameplay/ground_move.rs'
edit(p,'fn collect_rally_fields(\n    cells: &Cells, target: [i32; 2], starts: &[bool], needed: usize,\n) -> (Vec<[i32; 2]>, Vec<u32>) {','''#[cfg(test)]
fn collect_rally_fields(
    cells: &Cells, target: [i32; 2], starts: &[bool], needed: usize,
) -> (Vec<[i32; 2]>, Vec<u32>) {
    collect_fields(cells, target, starts, needed, 0)
}
fn collect_fields(
    cells: &Cells, target: [i32; 2], starts: &[bool], needed: usize, min_depth: u32,
) -> (Vec<[i32; 2]>, Vec<u32>) {''')
edit(p,'if remaining == 0 && cutoff.is_some_and(|max| depth[i] > max) { break; }',
       'if remaining == 0 && cutoff.is_some_and(|max| depth[i] > max.max(min_depth)) { break; }')
edit(p,'/// Pick separate end cells connected to the click.', '''#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FormationOutcome { OpenTurtle, Fallback }

/// Validate the full shape before accepting it. No disconnected terrain, open
/// gates, bridges or tiles occupied by people outside the order may be used.
fn formation_fields(
    cells: &Cells, target: [i32; 2], start_flags: &[bool], depth: &[u32],
    facing: [i32; 2], slots: &[[i32; 2]],
) -> Option<Vec<[i32; 2]>> {
    let offsets = (-3i32..=3).flat_map(|x| (-3i32..=3).map(move |y| [x,y]));
    let mut offsets: Vec<_> = offsets.collect();
    offsets.sort_unstable_by_key(|&d| (distance([0,0], d), d));
    for d in offsets {
        let center = adjacent(target, d);
        let mut fields = Vec::with_capacity(slots.len());
        for &slot in slots {
            let p = formations::place(center, facing, slot);
            if !parking(cells, p) { break; }
            let at = cells.index(p);
            if depth[at] == u32::MAX || !(cells.free(1, p) || start_flags[at]) { break; }
            fields.push(p);
        }
        if fields.len() == slots.len() { return Some(fields); }
    }
    None
}

/// Pick separate end cells connected to the click.''')
edit(p,'    click: [u16; 2],\n) -> movement::Group {','''    click: [u16; 2],
    formation: Option<(Formation, &Catalog)>,
) -> (movement::Group, Option<FormationOutcome>) {''')
edit(p,'        return group;\n    }\n    let start =','''        return (group, (formation.is_some() && ids.len() > 1)
            .then_some(FormationOutcome::Fallback));
    }
    let start =''')
edit(p,'    let (fields, depth) = collect_rally_fields(cells, target, &starts, units.len());','''    let arrangement = formation.map(|(kind, catalog)| {
        let (melee, ranged): (Vec<_>, Vec<_>) = units.iter().copied()
            .partition(|&i| combat::max_range(m, catalog, i) == 0);
        let shape = formations::layout(kind, melee.len(), ranged.len());
        let size = shape.slots.iter().map(|p| p[0].unsigned_abs().max(p[1].unsigned_abs())).max().unwrap_or(0);
        let n = units.len() as i32;
        let origin = [0,1].map(|axis| units.iter().map(|&i| start(i)[axis]).sum::<i32>() / n);
        (melee, ranged, shape, size, formations::forward(origin, target))
    });
    let min_depth = arrangement.as_ref().map_or(0, |a| a.3 + 3);
    let (fields, depth) = collect_fields(cells, target, &starts, units.len(), min_depth);
    let mut outcome = None;''')
edit(p,'    // A selected unit already on one of the chosen cells can keep it.', '''    let mut extent = 0;
    if let Some((mut melee, mut ranged, shape, size, facing)) = arrangement {
        if remaining.len() == units.len()
            && let Some(ends) = formation_fields(cells, target, &starts, &depth, facing, &shape.slots)
        {
            extent = size as i32 + 3;
            let front = melee.len();
            for (slot, end) in ends.into_iter().enumerate() {
                let role = if slot < front { &mut melee } else { &mut ranged };
                let k = role.iter().enumerate().min_by_key(|&(_, &i)| (distance(start(i), end), i)).unwrap().0;
                assigned.insert(role.swap_remove(k), end);
            }
            if shape.open_turtle { outcome = Some(FormationOutcome::OpenTurtle); }
        } else {
            outcome = Some(FormationOutcome::Fallback);
        }
    }
    if assigned.is_empty() {
    // A selected unit already on one of the chosen cells can keep it.''')
edit(p,'    let radius = (units.len() as u32).isqrt() as i32 + 1;', '''    }
    let radius = ((units.len() as u32).isqrt() as i32 + 1).max(extent);''')
edit(p,'    group\n}\n\n/// Search', '    (group, outcome)\n}\n\n/// Search')

h='hud.rs'
edit(h,'    pub command_menu: Option<String>,','''    pub command_menu: Option<String>,
    #[serde(skip)]
    pub formations_open: bool,
    #[serde(skip)]
    pub formation: Option<crate::gameplay::Formation>,''')
edit(h,'        self.command_menu = None;\n        self.command_history.clear();','''        self.command_menu = None;
        self.formations_open = false;
        self.formation = None;
        self.command_history.clear();''')
edit(h,'        let mut slavic_buildings = BTreeMap::new();','''        let mut slavic_buildings = BTreeMap::new();
        for (key, png) in [
            ("ot_formations", &include_bytes!("gameplay/formation_art/menu.png")[..]),
            ("ot_formation_line", &include_bytes!("gameplay/formation_art/line.png")[..]),
            ("ot_formation_wedge", &include_bytes!("gameplay/formation_art/wedge.png")[..]),
            ("ot_formation_turtle", &include_bytes!("gameplay/formation_art/turtle.png")[..]),
            ("ot_formation_double", &include_bytes!("gameplay/formation_art/double.png")[..]),
        ] {
            slavic_buildings.insert(key.into(), Bitmap::decode_png(png)?);
        }''')
edit(h,'    // Civilization of the costs: the selected object\'s, else the player\'s.', '''    let formations = crate::gameplay::formations_enabled() && state.command_menu.is_none()
        && state.selected.iter().any(|&i| mission.objects.get(i).is_some_and(|o|
            mission.commands_at(i) && crate::gameplay::formation_unit(o, library)));
    let polish = crate::lang::current() == crate::lang::Language::Polish;
    let formation_command = |order: &str, label: String, icon: usize| Command {
        unavailable: None, order: order.into(), icon, label,
        hotkey: String::new(), cost: None, submenu: None,
    };
    if formations && state.formations_open {
        let mut choices: Vec<_> = crate::gameplay::Formation::ALL.iter().map(|&kind|
            formation_command(kind.order(), kind.label(polish).into(), 0)
        ).collect();
        choices.push(formation_command("ot_formations_back", if polish { "Wróć" } else { "Back" }.into(), 122));
        return choices;
    }
    // Civilization of the costs: the selected object's, else the player's.''')
edit(h,'    result\n}\nfn pages(count:', '''    if formations {
        let label = if polish { "Szyki" } else { "Formations" };
        result.push(formation_command("ot_formations", state.formation.map_or_else(
            || label.into(), |kind| format!("{label}: {}", kind.label(polish))), 0));
    }
    result
}
fn pages(count:''')
edit(h,'key=="hen" || key.starts_with("sl_")','key=="hen" || key.starts_with("sl_") || key.starts_with("ot_formation")')
edit(h,'        let pressed=watching ||','''        let formation_selected = v.state.formations_open && v.state.formation.is_some_and(|kind| kind.order() == list[index].order);
        let pressed=watching || formation_selected ||''')

f='frontend/mission.rs'
edit(f,'    if command.order.starts_with("active/") { return; }','''    if command.order.starts_with("active/") { return; }
    if retzar::gameplay::formations_enabled() {
        let polish = retzar::lang::current() == retzar::lang::Language::Polish;
        if command.order == "ot_formations" {
            ui.target_order = None;
            ui.hud.formations_open = true;
            ui.hud.page = 0;
            menu.dirty = true;
            return;
        }
        if command.order == "ot_formations_back" {
            ui.hud.formations_open = false;
            ui.hud.page = 0;
            menu.dirty = true;
            return;
        }
        if let Some(kind) = retzar::gameplay::Formation::ALL.into_iter().find(|f| f.order() == command.order) {
            ui.hud.formation = (ui.hud.formation != Some(kind)).then_some(kind);
            ui.hud.formations_open = false;
            ui.hud.page = 0;
            menu.notice = ui.hud.formation.map_or_else(
                || if polish { "Bez szyku" } else { "No formation" }.into(),
                |kind| format!("{}: {}", if polish { "Szyk" } else { "Formation" }, kind.label(polish)));
            menu.dirty = true;
            return;
        }
    }''')
edit(f,'        } else if let Some(previous) = ui.hud.command_history.pop() {','''        } else if ui.hud.formations_open {
            ui.hud.formations_open = false;
            ui.hud.page = 0;
        } else if let Some(previous) = ui.hud.command_history.pop() {''')
edit(f,'                    point: Some([world.x, -world.y]),\n','''                    point: Some([world.x, -world.y]),
                    formation: if !shift && picked.is_none() { ui.hud.formation } else { None },
''')

shutil.copyfile(here / 'formations.rs', root / 'gameplay' / 'formations.rs')
art = root / 'gameplay' / 'formation_art'
art.mkdir()
for name in ['menu','line','wedge','turtle','double']:
    shutil.copyfile(here / (name+'.png'), art / (name+'.png'))
print("Installed four formations + embedded icons and player-only opt-in.")
p = root / 'gameplay' / 'ground_move.rs'
with p.open('a', encoding='utf-8', newline='\n') as f:
    f.write((here / 'terrain_tests.rs').read_text(encoding='utf-8'))
