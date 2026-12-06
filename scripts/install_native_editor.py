"""Install the native editor entry point into the assembled engine source.
Fail closed if the release source layout changes; do not overwrite main.rs
or frontend/mod.rs with a potentially older full copy.
"""
import argparse
from pathlib import Path


def insert_once(text, anchor, replacement, marker):
    if marker in text:
        if replacement not in text:
            raise ValueError(f"Existing incompatible editor hook: {marker}")
        return text
    if text.count(anchor) != 1:
        raise ValueError(f"Expected exactly one source anchor: {anchor!r}")
    return text.replace(anchor, replacement, 1)


def patch(root):
    frontend = root / "src/frontend/mod.rs"
    main = root / "src/main.rs"
    if not (root / "src/frontend/editor.rs").is_file():
        raise ValueError("Missing DEV01 editor module; apply source overlay first")
    assets_path = root / "src/assets.rs"
    assets = assets_path.read_text(encoding="utf-8")
    for signature, hook in [
        ("pub fn contains(&self, name: &str) -> bool {", "if crate::world::mod_objects::active().image(name).is_some(){ return true; }"),
        ("pub fn original(&self, name: &str) -> Result<Vec<u8>> {", "if let Some(bytes)=crate::world::mod_objects::active().image(name){ return Ok(bytes.to_vec()); }"),
    ]:
        assets = insert_once(assets, signature, signature + "\n        " + hook, hook)
    assets_path.write_text(assets, encoding="utf-8")
    front = frontend.read_text(encoding="utf-8")
    entry = main.read_text(encoding="utf-8")
    front = insert_once(front, "mod scene;", "mod scene;\npub(crate) mod editor;", "pub(crate) mod editor;")
    anchor = "fn run(locations: &Locations, args: &[String]) -> Result<()> {"
    replacement = anchor + '''
    retzar::world::mod_objects::initialize(&locations.root)?;
    // OpenTzar native editor: do not enter the normal gameplay frontend.
    if args.iter().any(|a| a == "--editor") {
        let map = value(args, "--editor").filter(|p| !p.starts_with("--"));
        return frontend::editor::run(locations, map.map(std::path::Path::new));
    }'''
    entry = insert_once(entry, anchor, replacement, "// OpenTzar native editor:")
    scenario_path = root / "src/scenario.rs"
    menu_path = root / "src/menu.rs"
    scenario = scenario_path.read_text(encoding="utf-8")
    menu = menu_path.read_text(encoding="utf-8")
    if "// OpenTzar editor map catalogue" not in scenario:
        if "pub struct ScenarioCatalog" not in scenario or "fn scenario(" not in scenario:
            raise ValueError("Unexpected scenario catalogue layout")
        scenario += r'''
// OpenTzar editor map catalogue: read only from the player's own directory.
impl ScenarioCatalog {
    pub fn append_editor_maps(&mut self, root: &Path) {
        let Ok(entries) = std::fs::read_dir(root.join("editor-maps")) else { return; };
        let mut files: Vec<_> = entries.filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wmp")))
            .collect();
        files.sort();
        for f in files {
            let item = Container::open(&f).and_then(|c| scenario(&c, &f, None, true));
            match item {
                Ok(mut m) => {
                    m.id = format!("editor::{}", m.id);
                    if let Some(stem) = f.file_stem() {
                        m.title = format!("{} ({})", m.title, stem.to_string_lossy());
                    }
                    if !self.missions.iter().any(|old| old.id == m.id) {
                        self.missions.push(m);
                    }
                }
                Err(e) => eprintln!("Skipping editor map {}: {}", f.display(), e),
            }
        }
    }
}
'''
    menu = insert_once(menu, "fn load(source: &Path) -> Result<Self> {\n        let catalog = ScenarioCatalog::load(source)?;",
        "fn load(source: &Path, root: &Path) -> Result<Self> {\n        let mut catalog = ScenarioCatalog::load(source)?;\n        catalog.append_editor_maps(root);", "catalog.append_editor_maps(root);")
    menu = menu.replace("Texts::load(source)?", "Texts::load(source, root)?")
    menu = menu.replace("Texts::load(&self.source)?", "Texts::load(&self.source, &self.root)?")
    if "// OpenTzar editor campaign catalogue" not in scenario:
        scenario += r'''
// OpenTzar editor campaign catalogue: only the player's own WCM directory.
impl ScenarioCatalog {
    pub fn append_editor_campaigns(&mut self, root: &Path) {
        let Ok(entries) = std::fs::read_dir(root.join("editor-campaigns")) else { return; };
        let mut files: Vec<_> = entries.filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wcm")))
            .collect();
        files.sort();
        for f in files {
            let item = (|| -> Result<Campaign> {
                let draft = crate::world::editor_catalog::campaign::Draft::open_file(&f)?;
                let c = Container::open(&f)?;
                let title = draft.description.lines().next().unwrap_or("").trim().to_owned();
                let mut missions = Vec::new();
                let mut next = Vec::new();
                for m in &draft.missions {
                    let nested = format!("MAPS/{}.wmp", m.name);
                    let map = c.open_nested(&nested)?;
                    let mut entry = scenario(&map, &f, Some(nested.clone()), m.start)?;
                    // Each WMP may share the same internal header stem. Stable
                    // campaign mission IDs must include the nested filename.
                    entry.id = format!("editor-campaign::{}::{}", f.file_name().unwrap_or_default().to_string_lossy(), map_key(&nested)).to_ascii_lowercase();
                    next.push(next_maps(&map, &entry.header));
                    missions.push(entry);
                }
                Ok(Campaign { title, description: draft.description, missions: story_order(missions, &next) })
            })();
            match item {
                Ok(c) => self.campaigns.push(c),
                Err(e) => eprintln!("Skipping editor campaign {}: {}", f.display(), e),
            }
        }
    }
}
#[cfg(test)]
mod editor_campaign_catalog_tests {
    use super::*;
    #[test]
    fn editor_campaign_catalog_stable_ids(){
        use crate::world::editor_catalog::{campaign::Draft,newmap};
        let root=std::env::temp_dir().join(format!("ot-campaign-catalog-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("editor-campaigns")).unwrap();
        let mut d=Draft{description:"Test kampanii".into(),missions:vec![]};
        d.import("Pierwsza",newmap::create(64,"grass").unwrap()).unwrap();
        d.import("Druga",newmap::create(96,"grass").unwrap()).unwrap();
        d.missions[1].start=true;
        d.save_as(&root.join("editor-campaigns/test.wcm")).unwrap();
        let mut catalog=ScenarioCatalog::default();
        catalog.append_editor_campaigns(&root);
        assert_eq!(catalog.campaigns.len(),1);
        let missions=&catalog.campaigns[0].missions;
        assert_eq!(missions.len(),2);
        assert_ne!(missions[0].id,missions[1].id);
        assert_eq!(find_mission(missions,"MAPS/Druga.wmp"),Some(1));
        assert_eq!(missions[1].grid().unwrap().side,96);
        assert_eq!(catalog.locate(&missions[1].id),Some((Some(0),1)));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
'''
    menu = insert_once(menu, "catalog.append_editor_maps(root);", "catalog.append_editor_maps(root);\n        catalog.append_editor_campaigns(root);", "catalog.append_editor_campaigns(root);")
    scenario_path.write_text(scenario, encoding="utf-8")
    menu_path.write_text(menu, encoding="utf-8")
    # Both files are checked before either is changed.
    frontend.write_text(front, encoding="utf-8")
    main.write_text(entry, encoding="utf-8")
    # UI13: use the same registered nation IDs for scripted creation as map placement.
    scripting_path = root / "src/gameplay/scripting.rs"
    scripting = scripting_path.read_text(encoding="utf-8")
    old_spawn = """                if let Some([x1, y1, x2, y2]) = self.area(&area)
                    && (class as usize) < CLASSES.len()
                {
                    let side = self.g.side as i32 - 1;
                    // The last byte is the record's civilization (0x4bbd1c),
                    // whatever the kingdom's; 0 takes the first block of the
                    // class, the European (0x497940).
                    let civ = match civilization {
                        1..=3 => civilization,
                        _ => 1,
                    };"""
    new_spawn = """                if let Some([x1, y1, x2, y2]) = self.area(&area)
                    && (class as usize) < CLASSES.len()
                    && let Some(civ) = crate::world::mod_objects::scripted_spawn_civilization(class as usize, civilization)
                {
                    let side = self.g.side as i32 - 1;
                    // Resolve the explicit WMP nation ID; never substitute Europe for a missing mod."""
    scripting = insert_once(scripting, old_spawn, new_spawn, "mod_objects::scripted_spawn_civilization(")
    if "// OpenTzar diplomacy runtime regression" not in scripting:
        scripting += r'''
// OpenTzar diplomacy runtime regression
#[cfg(test)]
mod editor_diplomacy_runtime_tests {
    use super::*;
    use crate::world::editor_catalog::triggers::DiplomaticRelation;
    #[test]
    fn editor_trigger_diplomacy_runtime_negotiation() {
        let mut m = MissionWorld { diplomacy: vec![0x10;64], ..Default::default() };
        fn offer(m:&mut MissionWorld,a:u8,b:u8,stance:DiplomaticRelation){
            let new=stance.flags()|relation(m,a,b)&0x70;
            merge_relation(m,a,b,new);
        }
        offer(&mut m,1,2,DiplomaticRelation::Ally);
        assert_eq!(m.diplomacy[1]&0x70,0x10);
        offer(&mut m,2,1,DiplomaticRelation::Ally);
        assert_eq!(m.diplomacy[1]&0x70,0x40);
        assert_eq!(m.diplomacy[8]&0x70,0x40);
        offer(&mut m,1,2,DiplomaticRelation::Neutral);
        offer(&mut m,2,1,DiplomaticRelation::Neutral);
        assert_eq!(m.diplomacy[1]&0x70,0x20);
        assert_eq!(m.diplomacy[8]&0x70,0x20);
        offer(&mut m,1,2,DiplomaticRelation::Enemy);
        assert_eq!(m.diplomacy[1]&0x70,0x10);
        assert_eq!(m.diplomacy[8]&0x70,0x10);
    }
}
'''
    scripting_path.write_text(scripting, encoding="utf-8")
    # RC1: explicit, versioned inventory data, consumed only for a new mission.
    world_path = root / "src/world.rs"
    world = world_path.read_text(encoding="utf-8")
    world = insert_once(world, "pub struct MissionWorld {\n", "pub struct MissionWorld {\n    #[serde(skip)]\n    pub initial_inventory: Vec<[u16;2]>,\n", "pub initial_inventory:")
    anchor = "        // Zero and 255 are native sentinels. Only playable objects and active"
    world = insert_once(world, anchor, "        result.initial_inventory = editor_catalog::inventory::read(c, grid, &result)?;\n" + anchor, "result.initial_inventory = editor_catalog::inventory::read")
    world_path.write_text(world, encoding="utf-8")
    gp = root / "src/gameplay.rs"
    gameplay = gp.read_text(encoding="utf-8")
    if "// OpenTzar initial inventory RC1" not in gameplay:
        gameplay += r'''
// OpenTzar initial inventory RC1
pub fn validate_initial_inventory(m:&MissionWorld,lib:&ObjectLibrary,c:&Catalog,pairs:&[[u16;2]])->crate::Result<Vec<[usize;2]>>{
    let pairs=crate::world::editor_catalog::inventory::resolve(m,pairs)?;
    let mut counts=std::collections::BTreeMap::new();
    for &[h,j] in &pairs{
        if !accepts(lib,c,&m.objects[h],&m.objects[j]){
            return Err(format!("Jednostka #{} nie może nosić przedmiotu #{}",m.objects[h].id,m.objects[j].id).into());
        }
        let count=counts.entry(h).or_insert(0usize);*count+=1;
        if *count>holder_room(m,lib,&m.objects[h])as usize{
            return Err(format!("Brak miejsca w ekwipunku jednostki #{}",m.objects[h].id).into());
        }
    }
    Ok(pairs)
}
pub fn apply_initial_inventory(sim:&mut Simulation,m:&mut MissionWorld,lib:&ObjectLibrary,c:&Catalog)->crate::Result<()>{
    if m.initial_inventory.is_empty(){return Ok(());}
    let pairs=validate_initial_inventory(m,lib,c,&m.initial_inventory)?;
    let mut counts=std::collections::BTreeMap::new();
    for &[h,j] in &pairs{
        if h>=sim.objects.len()||j>=sim.objects.len()||m.objects[h].health==0||
            sim.objects[h].holder.is_some()||sim.objects[j].holder.is_some(){
            return Err("Nie można przypisać wyposażenia w stanie początkowym".into());
        }
        let count=counts.entry(h).or_insert(sim.objects[h].contents.len());*count+=1;
        if *count>holder_capacity(sim,m,lib,h){return Err("Ekwipunek początkowy jest pełny".into());}
    }
    for [h,j] in pairs{
        garrison(sim,m,h,j);
        refresh_equipment(sim,m,j);
    }
    m.initial_inventory.clear();
    Ok(())
}
'''
    gp.write_text(gameplay, encoding="utf-8")
    game_path = root / "src/game.rs"
    game = game_path.read_text(encoding="utf-8")
    game = insert_once(game, "        mission.conversations.clear();", "        mission.conversations.clear();\n        mission.initial_inventory.clear();", "mission.initial_inventory.clear();")
    if "// OpenTzar start with scenario inventory" not in game:
        game += r'''
// OpenTzar start with scenario inventory
pub fn start_with_assets(
    assets:&GameAssets,mission:&mut MissionWorld,grid:&MapGrid,library:&ObjectLibrary,
    biome:&str,selection:&Selection,setup:Option<&GameSetup>,climate:Climate,
)->Result<()>{
    start(mission,grid,library,biome,selection,setup,climate)?;
    if !mission.initial_inventory.is_empty(){
        let catalog=crate::gameplay::Catalog::load(assets)?;
        let mut sim=mission.simulation.take().ok_or("Brak symulacji")?;
        let result=crate::gameplay::apply_initial_inventory(&mut sim,mission,library,&catalog);
        mission.simulation=Some(sim);
        result?;
    }
    Ok(())
}
'''
    game_path.write_text(game, encoding="utf-8")
    for filename, anchor, replacement in [
        ("src/frontend/scene.rs", "    retzar::game::start(\n        &mut mission,", "    retzar::game::start_with_assets(\n        assets,\n        &mut mission,"),
        ("src/bin/retzar-arena.rs", "    game::start(\n        &mut mission,", "    game::start_with_assets(\n        assets,\n        &mut mission,"),
    ]:
        p = root / filename
        source = p.read_text(encoding="utf-8")
        source = insert_once(source, anchor, replacement, "game::start_with_assets(")
        p.write_text(source, encoding="utf-8")
    import shutil
    fixture = Path(__file__).resolve().parents[1] / "editor/test-mods"
    shutil.copytree(fixture, root / "tests/survey-profile/Mods", dirs_exist_ok=True)
    print("Native editor entry point installed (regular game path unchanged)")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path, help="assembled build19/src directory")
    patch(p.parse_args().source)
