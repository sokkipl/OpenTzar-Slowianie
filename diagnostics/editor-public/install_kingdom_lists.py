"""Install the editor-only kingdom technology picker on WMP 1.8 TEST03."""
from pathlib import Path
import sys
root = Path(sys.argv[1]) / "src/frontend"
def once(s, a, b):
    if s.count(a) != 1:
        raise ValueError(f"Unexpected anchor: {a[:80]!r}")
    return s.replace(a,b,1)
p = root / "editor.rs"
s = p.read_text(encoding="utf-8")
a = s.index("fn technology_catalogue(e:")
b = s.index("fn checked(", a)
s = s[:a] + '''fn technology_catalogue(e: &Editor, nation: u8) -> Result<native_dialog::TechnologyCatalogue> {
    use world::editor_catalog::technology::valid_name;
    let scene = e.opened.as_ref().ok_or("Brak otwartej mapy")?;
    let menus = retzar::assets::Ini::parse(&e.assets.get("DATA/MENU.INI")?);
    let orders = retzar::assets::Ini::parse(&e.assets.get("DATA/ORDERS.INI")?);
    let tech = retzar::assets::Ini::parse(&e.assets.get("DATA/TECHNOLOGIES.INI")?);
    let upgrades = retzar::assets::Ini::parse(&e.assets.get("DATA/UPGRADES.INI")?);
    let locale = retzar::assets::Ini::locale(&e.assets)?;
    let mut own: native_dialog::TechnologyCatalogueMap = Default::default();
    let mut all: native_dialog::TechnologyCatalogueMap = Default::default();
    let label_order = |order: &str, key: &str| {
        let label = retzar::chram::label(order).map(str::to_owned)
            .unwrap_or_else(|| locale.label("orders_names", order));
        if label.eq_ignore_ascii_case(key) { key.to_owned() } else { format!("{label} [{key}]") }
    };
    let mut roots = Vec::new();
    for (civ, class, label) in &e.palette {
        let Some(&key) = world::CLASSES.get(*class) else { continue; };
        let idx = usize::from(world::class::is_unit(*class));
        if valid_name(key) {
            let display = format!("{label} [{key}]");
            if *civ == nation || *civ == 0 { own[idx].insert(key.into(), display.clone()); }
            all[idx].entry(key.into()).or_insert(display);
        }
        if *civ == nation && let Ok(o) = world::editor_catalog::preview_object(
            &scene.library, *class, nation, templates::nation_class_allowed)
            && let Some(menu) = scene.library.property(&o, "menu") {
            roots.push(menu.to_owned());
            if menu == "e_galleon" { roots.extend((2..=6).map(|n| format!("e_galleon{n}"))); }
            if *class == 14 { roots.push("spy_add".into()); }
        }
    }
    let add_order = |db: &mut native_dialog::TechnologyCatalogueMap, order: &str| {
        let key = orders.get(order, "classname").unwrap_or(order).trim().to_ascii_lowercase();
        if !valid_name(&key) { return; }
        let action = orders.get(order, "action").unwrap_or(order);
        let mut add = |idx: usize| {
            let label = label_order(order, &key);
            db[idx].entry(key.clone()).and_modify(|old| {
                if old == &key { *old = label.clone(); }
            }).or_insert(label);
        };
        match action.split_whitespace().next().unwrap_or("").to_ascii_lowercase().as_str() {
            "technology" => { add(2); add(4); }
            "upgrade" => add(3),
            _ => {}
        }
    };
    for key in tech.section_names().filter(|n| valid_name(n)) {
        all[2].insert(key.into(), key.into()); all[4].insert(key.into(), key.into());
    }
    for key in upgrades.section_names().filter(|n| valid_name(n)) {
        all[3].insert(key.into(), key.into());
    }
    for order in orders.section_names() { add_order(&mut all, order); }
    // Read the same menu graph as the game, including locked research and
    // submenus. Do not infer the owning nation from translated labels.
    let mut seen = std::collections::BTreeSet::new();
    while let Some(menu) = roots.pop() {
        if !seen.insert(menu.to_ascii_lowercase()) { continue; }
        for (order, _) in menus.entries(&menu) {
            if nation != world::SLAVS && (order.starts_with("sl_") || order.starts_with("te_sl_")) { continue; }
            add_order(&mut own, order);
            if let Some(sub) = orders.get(order, "submenu") { roots.push(sub.to_owned()); }
        }
    }
    // Keep the selected nation's own label for shared stable IDs.
    for (all, own) in all.iter_mut().zip(&own) {
        all.extend(own.iter().map(|(key, label)| (key.clone(), label.clone())));
    }
    Ok(native_dialog::TechnologyCatalogue { own, all })
}
''' + s[b:]
s = once(s,'''                let catalogue=technology_catalogue(e)?;
                let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active).map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
                match native_dialog::technology_dialog(owner,&players,&catalogue,&lists){''','''                let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active)
                    .map(|(i,k)|((i+1)as u8, k.civilization, k.name.clone(), race(k.civilization))).collect::<Vec<_>>();
                let choice=native_dialog::technology_choice(owner,&players);
                let pick=match choice {
                    native_dialog::Dialog::Accepted((player,nation,category))=>{
                        let catalogue=technology_catalogue(e,nation)?;
                        native_dialog::technology_dialog(owner,player,race(nation),category,&catalogue,&lists)
                    }
                    native_dialog::Dialog::Cancelled=>native_dialog::Dialog::Cancelled,
                    native_dialog::Dialog::Unavailable=>native_dialog::Dialog::Unavailable,
                };
                match pick {''')
p.write_text(s,encoding="utf-8")
p=root/"editor/native_dialog.rs"
s=p.read_text(encoding="utf-8")
a=s.index("use retzar::world::editor_catalog::technology::{Lists,LABELS,valid_name};")
b=s.index("pub fn edit_trigger_step(",a)
s=s[:a]+'''#[path = "technology_picker.rs"]
mod technology_picker;
pub use technology_picker::{TechnologyCatalogue,TechnologyCatalogueMap,technology_choice,technology_dialog};

'''+s[b:]
s=once(s,"enum Kind{Label,Disabled,Button,","enum Kind{Label,Disabled,Button,List,")
s=once(s,"            Kind::Combo(..)=>(0x50210003,0x85), // dropdown list","            Kind::List=>(0x50a10101,0x83), // LISTBOX: notify, scroll, border, tab, no integral height\n            Kind::Combo(..)=>(0x50210003,0x85), // dropdown list")
a=s.index("    #[test]\n    fn editor_scenario_technology_dialog(){")
b=s.index("    #[test]",a+12)
s=s[:a]+s[b:]
p.write_text(s,encoding="utf-8")
from shutil import copyfile
copyfile(Path(__file__).with_name("technology_picker.rs"),root/"editor/technology_picker.rs")
