"""Install TEST02 on top of the verified TEST01 source, never on a user's game."""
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
edit(g,'pub use formations::Formation;', '''pub use formations::Formation;
pub fn formation_mounted(o: &MapObject) -> bool {
    matches!(crate::world::CLASSES.get(o.class).copied(),
        Some("knight" | "horse_archer" | "horse_samurai" | "heavy_cavalry"
            | "rider" | "lancer" | "retainer" | "heavyhorse"))
}''')

p='gameplay/ground_move.rs'
edit(p,'''    let arrangement = formation.map(|(kind, catalog)| {
        let (melee, ranged): (Vec<_>, Vec<_>) = units.iter().copied()
            .partition(|&i| combat::max_range(m, catalog, i) == 0);
        let shape = formations::layout(kind, melee.len(), ranged.len());''','''    let arrangement = formation.and_then(|(kind, catalog)| {
        use formations::Role;
        let mut melee = Vec::new();
        let mut ranged = Vec::new();
        let mut mounted = Vec::new();
        for &i in &units {
            if !Formation::BASIC.contains(&kind) && formation_mounted(&m.objects[i]) {
                mounted.push(i);
            } else if combat::max_range(m, catalog, i) != 0 {
                ranged.push(i);
            } else {
                melee.push(i);
            }
        }
        let (shape, roles) = formations::plan(kind, melee.len(), ranged.len(), mounted.len())?;'''.replace('        use formations::Role;\n',''))
edit(p,'''        (melee, ranged, shape, size, formations::forward(origin, target))
    });
    let min_depth = arrangement.as_ref().map_or(0, |a| a.3 + 3);''','''        Some((melee, ranged, mounted, shape, roles, size, formations::forward(origin, target)))
    });
    let min_depth = arrangement.as_ref().map_or(0, |a| a.5 + 3);''')
edit(p,'''    let mut outcome = None;
    let mut remaining:''','''    let mut outcome = (formation.is_some() && arrangement.is_none()).then_some(FormationOutcome::Fallback);
    let mut remaining:''')
edit(p,'''    if let Some((mut melee, mut ranged, shape, size, facing)) = arrangement {''','''    if let Some((mut melee, mut ranged, mut mounted, shape, roles, size, facing)) = arrangement {''')
edit(p,'''            let front = melee.len();
            for (slot, end) in ends.into_iter().enumerate() {
                let role = if slot < front { &mut melee } else { &mut ranged };''','''            for (role, end) in roles.into_iter().zip(ends) {
                let role = match role {
                    formations::Role::Melee => &mut melee,
                    formations::Role::Ranged => &mut ranged,
                    formations::Role::Mounted => &mut mounted,
                };''')

h='hud.rs'
edit(h,'''    pub formations_open: bool,
    #[serde(skip)]
    pub formation:''','''    pub formations_open: bool,
    #[serde(skip)]
    pub formation_group: u8,
    #[serde(skip)]
    pub formation:''')
edit(h,'''        self.formations_open = false;
        self.formation = None;''','''        self.formations_open = false;
        self.formation_group = 0;
        self.formation = None;''')
keys='shield phalanx checker corridors oblique_left oblique_right rhombus wings arc loose triple infantry mixed'.split()
anchor='            ("ot_formation_double", &include_bytes!("gameplay/formation_art/double.png")[..]),'
edit(h,anchor,anchor+'\n'+'\n'.join(f'            ("ot_formation_{key}", &include_bytes!("gameplay/formation_art/{key}.png")[..]),' for key in keys))
edit(h,'''    let formations = crate::gameplay::formations_enabled() && state.command_menu.is_none()
        && state.selected.iter().any(|&i| mission.objects.get(i).is_some_and(|o|
            mission.commands_at(i) && crate::gameplay::formation_unit(o, library)));''','''    let mut eligible = 0;
    let mut mounted = 0;
    if crate::gameplay::formations_enabled() && state.command_menu.is_none() {
        for &i in &state.selected {
            if let Some(o) = mission.objects.get(i).filter(|o|
                mission.commands_at(i) && crate::gameplay::formation_unit(o, library))
            {
                eligible += 1;
                mounted += usize::from(crate::gameplay::formation_mounted(o));
            }
        }
    }
    let formations = eligible > 0;''')
edit(h,'''        let mut choices: Vec<_> = crate::gameplay::Formation::ALL.iter().map(|&kind|
            formation_command(kind.order(), kind.label(polish).into(), 0)
        ).collect();
        choices.push(formation_command("ot_formations_back", if polish { "Wróć" } else { "Back" }.into(), 122));
        return choices;''','''        use crate::gameplay::Formation;
        let kinds: &[Formation] = match state.formation_group {
            1 => &Formation::INFANTRY,
            2 => &Formation::MIXED,
            _ => &Formation::BASIC,
        };
        let mut choices: Vec<_> = kinds.iter().map(|&kind| {
            let mut item = formation_command(kind.order(), kind.label(polish).into(), 0);
            if state.formation != Some(kind) && !kind.available(eligible, mounted) {
                item.unavailable = Some(kind.requirement(polish).into());
            }
            item
        }).collect();
        if state.formation_group == 0 {
            choices.push(formation_command("ot_formation_infantry", if polish { "Piechota" } else { "Infantry" }.into(), 0));
            choices.push(formation_command("ot_formation_mixed", if polish { "Jazda i szyki mieszane" } else { "Cavalry and mixed formations" }.into(), 0));
        }
        choices.push(formation_command("ot_formations_back", if polish { "Wróć" } else { "Back" }.into(), 122));
        return choices;''')

f='frontend/mission.rs'
edit(f,'''            ui.hud.formations_open = true;
            ui.hud.page = 0;''','''            ui.hud.formations_open = true;
            ui.hud.formation_group = 0;
            ui.hud.page = 0;''')
edit(f,'''        if command.order == "ot_formations_back" {
            ui.hud.formations_open = false;
            ui.hud.page = 0;''','''        if matches!(command.order.as_str(), "ot_formation_infantry" | "ot_formation_mixed") {
            ui.hud.formation_group = if command.order == "ot_formation_infantry" { 1 } else { 2 };
            ui.hud.page = 0;
            menu.dirty = true;
            return;
        }
        if command.order == "ot_formations_back" {
            if ui.hud.formation_group == 0 {
                ui.hud.formations_open = false;
            } else {
                ui.hud.formation_group = 0;
            }
            ui.hud.page = 0;''')
edit(f,'''        } else if ui.hud.formations_open {
            ui.hud.formations_open = false;
            ui.hud.page = 0;''','''        } else if ui.hud.formations_open {
            if ui.hud.formation_group == 0 {
                ui.hud.formations_open = false;
            } else {
                ui.hud.formation_group = 0;
            }
            ui.hud.page = 0;''')

shutil.copyfile(here / 'formations02.rs', root / 'gameplay' / 'formations.rs')
art = root / 'gameplay' / 'formation_art'
for key in keys:
    shutil.copyfile(here / (key+'.png'), art / (key+'.png'))
print("Installed 14 formations (mirrored oblique), three pages and embedded icons.")
