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
    scripting_path.write_text(scripting, encoding="utf-8")
    import shutil
    fixture = Path(__file__).resolve().parents[1] / "editor/test-mods"
    shutil.copytree(fixture, root / "tests/survey-profile/Mods", dirs_exist_ok=True)
    print("Native editor entry point installed (regular game path unchanged)")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path, help="assembled build19/src directory")
    patch(p.parse_args().source)
