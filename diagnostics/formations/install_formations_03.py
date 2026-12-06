"""Install TEST03 incrementally on the exact assembled TEST02 source."""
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

h='hud.rs'
edit(h,'''    pub formation_group: u8,
    #[serde(skip)]''','''    pub formation_group: u8,
    #[serde(skip)]
    pub formation_more: bool,
    #[serde(skip)]''')
edit(h,'''    pub fn selection_changed(&mut self) {''','''    pub fn formation_back(&mut self) {
        self.page = 0;
        match self.formation_group {
            0 => self.formations_open = false,
            5 => self.formation_group = 3,
            6 => self.formation_group = 4,
            _ if self.formation_more => self.formation_more = false,
            _ => self.formation_group = 0,
        }
    }

    pub fn selection_changed(&mut self) {''')
edit(h,'''        self.formation_group = 0;
        self.formation = None;''','''        self.formation_group = 0;
        self.formation_more = false;
        self.formation = None;''')

keys='category_infantry category_cavalry category_archers category_mixed theban horse_square horse_ring harrow nests stairs_left stairs_right fan alternating combined more'.split()
anchor='            ("ot_formation_mixed", &include_bytes!("gameplay/formation_art/mixed.png")[..]),'
edit(h,anchor,anchor+'\n'+'\n'.join(f'            ("ot_formation_{key}", &include_bytes!("gameplay/formation_art/{key}.png")[..]),' for key in keys)+'''
            ("ot_formation_steps_menu", &include_bytes!("gameplay/formation_art/stairs_left.png")[..]),
            ("ot_formation_slope_menu", &include_bytes!("gameplay/formation_art/oblique_left.png")[..]),''')
edit(h,'''        use crate::gameplay::Formation;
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
        return choices;''','''        use crate::gameplay::Formation;
        let nav = |order: &str, pl: &str, en: &str, icon| {
            formation_command(order, if polish {pl} else {en}.into(), icon)
        };
        let item = |kind: Formation, variant: bool| {
            let (order, label) = if variant {(kind.order(), kind.label(polish))}
                else {(kind.menu_key(), kind.menu_label(polish))};
            let mut button = formation_command(order, label.into(), 0);
            if state.formation != Some(kind) && !kind.available(eligible, mounted) {
                button.unavailable = Some(kind.requirement(polish).into());
            }
            button
        };
        let mut choices: Vec<_> = match state.formation_group {
            0 => vec![
                nav("ot_formation_category_infantry", "Piechota", "Infantry", 0),
                nav("ot_formation_category_cavalry", "Konnica", "Cavalry", 0),
                nav("ot_formation_category_archers", "Łucznicy", "Archers", 0),
                nav("ot_formation_category_mixed", "Mieszane", "Mixed", 0),
            ],
            mirror @ (5 | 6) => {
                let left = if mirror == 5 { Formation::StairsLeft } else { Formation::ObliqueLeft };
                vec![item(left, true), item(left.opposite().expect("paired formation"), true)]
            }
            _ if state.formation_more => Formation::SHARED[1..].iter().map(|&k| item(k, false)).collect(),
            category => {
                let kinds = match category {
                    1 => &Formation::INFANTRY,
                    2 => &Formation::CAVALRY,
                    3 => &Formation::ARCHERS,
                    _ => &Formation::MIXED,
                };
                let mut first: Vec<_> = kinds.iter().map(|&k| item(k, false)).collect();
                first.push(item(Formation::SHARED[0], false));
                first.push(nav("ot_formation_more", "Więcej szyków", "More formations", 0));
                first
            }
        };
        choices.push(nav("ot_formations_back", "Wróć", "Back", 122));
        debug_assert!(choices.len() <= COMMANDS_PER_PAGE);
        return choices;''')
edit(h,'''        let formation_selected = v.state.formations_open && v.state.formation.is_some_and(|kind| kind.order() == list[index].order);''','''        let formation_selected = v.state.formations_open && v.state.formation.is_some_and(|kind| {
            let key = list[index].order.as_str();
            kind.order() == key || match kind {
                crate::gameplay::Formation::StairsRight => key == "ot_formation_steps_menu",
                crate::gameplay::Formation::ObliqueRight => key == "ot_formation_slope_menu",
                _ => kind.menu_key() == key,
            }
        });''')
f='frontend/mission.rs'
edit(f,'''            ui.hud.formation_group = 0;
            ui.hud.page = 0;''','''            ui.hud.formation_group = 0;
            ui.hud.formation_more = false;
            ui.hud.page = 0;''')
a='        if matches!(command.order.as_str(), "ot_formation_infantry" | "ot_formation_mixed") {'
b='        if let Some(kind) = retzar::gameplay::Formation::ALL'
p=root/f
s=p.read_text()
assert s.count(a)==s.count(b)==1
p.write_text(s[:s.index(a)]+'''        let formation_group = match command.order.as_str() {
            "ot_formation_category_infantry" => Some(1),
            "ot_formation_category_cavalry" => Some(2),
            "ot_formation_category_archers" => Some(3),
            "ot_formation_category_mixed" => Some(4),
            "ot_formation_steps_menu" => Some(5),
            "ot_formation_slope_menu" => Some(6),
            _ => None,
        };
        if let Some(group) = formation_group {
            ui.hud.formation_group = group;
            ui.hud.formation_more = false;
            ui.hud.page = 0;
            menu.dirty = true;
            return;
        }
        if command.order == "ot_formation_more" {
            ui.hud.formation_more = true;
            ui.hud.page = 0;
            menu.dirty = true;
            return;
        }
        if command.order == "ot_formations_back" {
            ui.hud.formation_back();
            menu.dirty = true;
            return;
        }
'''+s[s.index(b):],encoding='utf-8',newline='\n')
edit(f,'''        } else if ui.hud.formations_open {
            if ui.hud.formation_group == 0 {
                ui.hud.formations_open = false;
            } else {
                ui.hud.formation_group = 0;
            }
            ui.hud.page = 0;''','''        } else if ui.hud.formations_open {
            ui.hud.formation_back();''')
shutil.copyfile(here / 'formations03.rs',root / 'gameplay' / 'formations.rs')
art = root / 'gameplay' / 'formation_art'
for key in keys:
    shutil.copyfile(here / (key+'.png'), art / (key+'.png'))
p=root/'hud.rs'
with p.open('a',encoding='utf-8',newline='\n') as f:
    f.write("""
#[cfg(test)]
mod formation_category_navigation_tests {
    use super::*;
    #[test]
    fn formation_back_unwinds_extra_pages_and_mirrored_submenus() {
        let mut hud = HudState { formations_open: true, formation_group: 5, ..Default::default() };
        hud.formation_back();
        assert_eq!(hud.formation_group, 3);
        hud.formation_more = true;
        hud.formation_back();
        assert!(!hud.formation_more);
        assert_eq!(hud.formation_group, 3);
        hud.formation_back();
        assert_eq!(hud.formation_group, 0);
        assert!(hud.formations_open);
        hud.formation_back();
        assert!(!hud.formations_open);
    }
}
""")
p=root/'gameplay'/'ground_move.rs'
with p.open('a',encoding='utf-8',newline='\n') as f:
    f.write("""
#[cfg(test)]
mod formation_combined_landing_tests {
    use super::*;
    use super::super::pathing::{BLOCKED, LAND};

    #[test]
    fn formation_combined_fits_beyond_a_gate_without_parking_in_it() {
        let mut cells = Cells { side: 52, word: vec![LAND; 52*52], trunks: 0, marks: vec![] };
        for y in 0..52 {
            if y != 25 { cells.set([20,y], BLOCKED, true); }
        }
        cells.set([20,25], GATEWAY, true);
        let mut starts = vec![false; cells.word.len()];
        starts[cells.index([10,25])] = true;
        let (shape, _) = formations::plan(Formation::Combined, 12, 8, 12).unwrap();
        let click = [34,25];
        let depth = collect_fields(&cells, click, &starts, 32, 14).1;
        assert_ne!(depth[cells.index([10,25])], u32::MAX);
        let endpoints = formation_fields(&cells, click, &starts, &depth, [1,0], &shape.slots).unwrap();
        assert_eq!(endpoints.len(), 32);
        assert!(endpoints.iter().all(|&p| p[0] > 20 && parking(&cells,p)));
        let gate = [20,25];
        let depth = collect_fields(&cells, gate, &starts, 32, 14).1;
        if let Some(ends) = formation_fields(&cells, gate, &starts, &depth, [1,0], &shape.slots) {
            assert!(ends.iter().all(|&p| p != gate && parking(&cells,p)));
        }
    }
}
""")
print('Installed 23 formation shapes (+ 2 mirrors), four approved icon categories and navigation.')
