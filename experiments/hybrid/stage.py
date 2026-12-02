#!/usr/bin/env python3
"""Stage HYBRID-TEST03 on an extracted TEST20.3 tree. No public-channel changes."""
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
here = Path(__file__).resolve().parent

def replace_once(s, old, new, label):
    n = s.count(old)
    if n != 1:
        raise SystemExit(f"{label}: expected exactly one anchor, found {n}")
    return s.replace(old, new, 1)

def read(path):
    return path.read_text(encoding="utf-8")

def write(path, s):
    path.write_text(s, encoding="utf-8")

world = root / "world.rs"
gameplay = root / "gameplay.rs"
lib = root / "lib.rs"
# MapObject literals with an explicit sight field are complete constructors.
# Constructors using ..Default::default() do not require a separate initializer.
# The build is a hard gate: unknown initializer layouts must be fixed, not ignored.
count = 0
for path in root.rglob("*.rs"):
    s = read(path)
    s2, n = re.subn(r"(?m)^(\s*)sight:\s*\[0(?:u8)?\s*;\s*8\]\s*,", r"\1hybrid_due: None,\n\1sight: [0; 8],", s)
    if n:
        write(path,s2)
        count += n
if not count:
    raise SystemExit("No full MapObject constructors matched")
print(f"Updated {count} explicit constructors")

s = read(world)
s = replace_once(s, "pub struct MapObject {", """pub struct MapObject {
    /// Simulation tick when experimental flight expires; None means native layer.
    #[serde(default)]
    pub hybrid_due: Option<u64>,""", "MapObject")
s = replace_once(s, "pub fn layer(&self, o: &MapObject) -> usize {", """pub fn layer(&self, o: &MapObject) -> usize {
        if o.hybrid_due.is_some() { return 0; }""", "dynamic layer")
write(world,s)

s = read(lib)
s = replace_once(s, "pub mod gameplay;", "pub mod gameplay;\npub mod hybrid_movement;", "module")
write(lib,s)
write(root / "hybrid_movement.rs", read(here / "hybrid_movement.rs"))

s = read(gameplay)
s = replace_once(s, '            && !c.permitted(&req.order, &o, lib)',
'''            && !(req.order == "hybrid_flight" && o.class == class::GRIFFIN)
            && !c.permitted(&req.order, &o, lib)''', "flight permission")
s = replace_once(s, '                "sl_eye" | "stop" | "stand_ground" | "hold_steady" => {',
'''                "hybrid_flight" if !script && o.class == class::GRIFFIN => {
                    hybrid_activate(sim,m,g,lib,i)?;
                }
                "sl_eye" | "stop" | "stand_ground" | "hold_steady" => {''', "flight command")
s = replace_once(s, "/// One 50 ms step of every object.\nfn step(", read(here / "adapter.rs") + "\n/// One 50 ms step of every object.\nfn step(", "adapter")
s = replace_once(s, "    movement::refresh(sim, m, g, lib);\n    if sim.ticks % 40 == 0 {",
"    movement::refresh(sim, m, g, lib);\n    hybrid_expire(sim,m,g,lib);\n    if sim.ticks % 40 == 0 {", "expiry hook")
write(gameplay,s)
print("Hybrid staging complete. Compile and run tests before using.")

hud = root / "hud.rs"
s = read(hud)
s = replace_once(s, "    let mut result: Vec<Command> = menu_entries",
"    let mut result: Vec<Command> = menu_entries", "HUD anchor")
s = replace_once(s, "    result\n}\nfn pages(count: usize)", '''    // HYBRID-TEST03: explicit command, visible first on a single friendly griffin.
    if state.command_menu.is_none()
        && let [i] = state.selected[..]
        && let Some(o) = mission.objects.get(i)
        && o.class == class::GRIFFIN && mission.commands_at(i)
    {
        let remaining = mission.simulation.as_ref().and_then(|sim| {
            o.hybrid_due.map(|due| due.saturating_sub(sim.ticks).div_ceil(20))
        });
        let cmd = Command {
            order: "hybrid_flight".into(),
            icon: skin.orders.get("move", "img").and_then(|s| s.trim().parse().ok()).unwrap_or(0),
            label: remaining.map_or_else(|| "LOT - 30 s".into(), |n| format!("LOT AKTYWNY - {n} s")),
            hotkey: String::new(),
            cost: None,
            unavailable: remaining.map(|n| format!("Lot aktywny: {n} s")),
            submenu: None,
        };
        result.insert(0,cmd);
    }
    result
}
fn pages(count: usize)''', "flight HUD command")
write(hud,s)

# Add the griffin as a genuinely separate unit; no original class is replaced.
import subprocess
subprocess.run([sys.executable, str(here / "griffin_art.py"), str(root / "griffin_art")], check=True)

s = read(world)
s = replace_once(s, "pub const CLASSES: [&str; 158]", "pub const CLASSES: [&str; 159]", "class count")
s = replace_once(s, '"javelin","watcher",', '"javelin","watcher","griffin",', "class table")
s = replace_once(s, "pub const WATCHER:usize=157;", "pub const WATCHER:usize=157;\n    pub const GRIFFIN: usize = 158;", "griffin class")
s = s.replace("TRIBAL..=WATCHER", "TRIBAL..=GRIFFIN").replace("class::TRIBAL..=class::WATCHER", "class::TRIBAL..=class::GRIFFIN")
s = replace_once(s, "        let tree_counts: Vec<Option<u8>> = a", '''        objects.insert("griffin".into(), Ini::parse(b"[general]\\nclass=griffin\\ntype=unit\\nteren=1\\n[comm]\\nimage=hy_griffin_walk\\nimage_idle=hy_griffin_idle\\nimage_attack=hy_griffin_attack\\nimage_die=hy_griffin_die\\nicon=BEAR\\n"));
        images.merge(Ini::parse(include_bytes!("griffin_art/motion.ini")));
        let tree_counts: Vec<Option<u8>> = a''', "griffin data")
s = replace_once(s, "    pub fn class_label(&self, o: &MapObject) -> String {", '''    pub fn class_label(&self, o: &MapObject) -> String {
        if o.class == class::GRIFFIN { return "Gryf".into(); }''', "griffin name")
s = replace_once(s, "    pub fn property(&self, o: &MapObject, key: &str) -> Option<&str> {", '''    pub fn property(&self, o: &MapObject, key: &str) -> Option<&str> {
        if o.class == class::GRIFFIN {
            if o.hybrid_due.is_some() {
                match key {
                    "image" => return Some("hy_griffin_fly"),
                    "image_idle" => return Some("hy_griffin_hover"),
                    "image_attack" => return Some("hy_griffin_flyattack"),
                    _ => {}
                }
            }
            if key == "menu" || key.starts_with("sound_") {
                if let Some(base) = self.objects.get("footman") {
                    return base.get("euro",key).or_else(|| base.get("comm",key));
                }
            }
        }''', "griffin poses and menu")
s = replace_once(s, "    fn sheet(&mut self, section: &str, slot: Option<usize>) -> Result<SheetKey> {", '''    fn sheet(&mut self, section: &str, slot: Option<usize>) -> Result<SheetKey> {
        if let Some(pose) = section.strip_prefix("hy_griffin_") {
            let key = (section.to_owned(), slot);
            if !self.sheets.contains_key(&key) {
                let (body, mask): (&[u8], &[u8]) = match pose {
                    "idle" => (include_bytes!("griffin_art/idle.rle"),include_bytes!("griffin_art/idle_mask.rle")),
                    "walk" => (include_bytes!("griffin_art/walk.rle"),include_bytes!("griffin_art/walk_mask.rle")),
                    "attack" => (include_bytes!("griffin_art/attack.rle"),include_bytes!("griffin_art/attack_mask.rle")),
                    "die" => (include_bytes!("griffin_art/die.rle"),include_bytes!("griffin_art/die_mask.rle")),
                    "fly" => (include_bytes!("griffin_art/fly.rle"),include_bytes!("griffin_art/fly_mask.rle")),
                    "hover" => (include_bytes!("griffin_art/hover.rle"),include_bytes!("griffin_art/hover_mask.rle")),
                    "flyattack" => (include_bytes!("griffin_art/flyattack.rle"),include_bytes!("griffin_art/flyattack_mask.rle")),
                    _ => return Err(invalid("Unknown griffin sheet")),
                };
                let mut sheet = SpriteSheet::decode(body)?;
                if let Some(slot) = slot {
                    let mask = SpriteSheet::decode(mask)?;
                    let palette = self.assets.get("IMAGES/PALETTE.BMP")?;
                    let start = 14 + crate::u32_at(&palette,14)? as usize + 4*(112+16*slot.min(7));
                    let ramp = palette.get(start..start+64).ok_or("Invalid griffin player palette")?;
                    for (dst,m) in sheet.image.rgba.chunks_exact_mut(4).zip(mask.image.rgba.chunks_exact(4)) {
                        if m[3] != 0 {
                            let p = (usize::from(m[0])*15/255)*4;
                            dst.copy_from_slice(&[ramp[p+2],ramp[p+1],ramp[p],255]);
                        }
                    }
                }
                self.sheets.insert(key.clone(),sheet);
            }
            return Ok(key);
        }''', "griffin sprite loader")
write(world,s)

selection = root / "selection.rs"
s = read(selection).replace("class::TRIBAL..=class::WATCHER", "class::TRIBAL..=class::GRIFFIN")
write(selection,s)

simulation = root / "simulation.rs"
s = read(simulation)
s = replace_once(s, "pub fn get(&self, o: &MapObject) -> ClassAttributes {", '''pub fn get(&self, o: &MapObject) -> ClassAttributes {
        if o.class == crate::world::class::GRIFFIN {
            let mut probe = o.clone();
            probe.class = crate::world::class::FOOTMAN;
            let mut base = self.get(&probe);
            base.health = 150;
            base.attack = 15;
            base.defence = 3;
            base.sight = 7;
            return base;
        }''', "griffin stats")
write(simulation,s)

s = read(gameplay)
s = replace_once(s, "pub fn action(&self, key: &str) -> String {", '''pub fn action(&self, key: &str) -> String {
        if key == "hybrid_recruit_griffin" { return "create griffin".into(); }''', "recruit action")
s = replace_once(s, "pub fn class_name(&self, key: &str) -> String {", '''pub fn class_name(&self, key: &str) -> String {
        if key == "hybrid_recruit_griffin" { return "griffin".into(); }''', "recruit class")
s = replace_once(s, "fn permitted(&self, key: &str, o: &MapObject, lib: &ObjectLibrary) -> bool {", '''fn permitted(&self, key: &str, o: &MapObject, lib: &ObjectLibrary) -> bool {
        if key == "hybrid_recruit_griffin" { return o.class == class::CASTLE && o.civilization == 1; }''', "castle Europe only")
s = replace_once(s, "pub fn stats(&self, o: &MapObject, name: &str, researches: &[String]) -> Stats {", '''pub fn stats(&self, o: &MapObject, name: &str, researches: &[String]) -> Stats {
        if name == "griffin" { return Stats { cost: [100,0,100,0], time_ms: 20_000, range: 1, mana_cost: 0 }; }''', "griffin costs")
s = replace_once(s, '                "create" | "technology" | "upgrade" => {', '''                "create" | "technology" | "upgrade" => {
                    if name == "griffin" && (o.class != class::CASTLE || o.civilization != 1) {
                        return Err("Gryf: tylko zamek Europy".into());
                    }''', "recruit validation")
# Reject the normal production fallback inside the building when no exit exists.
s = replace_once(s, "            let p = exit.unwrap_or([o.x, o.y]);", '''            if *class == class::GRIFFIN && exit.is_none() {
                sim.gameplay.actors[i].jobs.front_mut().unwrap().due_ms = Some(due + 2000);
                return false;
            }
            let p = exit.unwrap_or([o.x, o.y]);''', "safe griffin spawn")
write(gameplay,s)

s = read(hud)
s = replace_once(s, "    // HYBRID-TEST03: explicit command, visible first on a single friendly griffin.", '''    // HYBRID-TEST03: recruit from the European castle only.
    if state.command_menu.is_none()
        && !state.selected.is_empty()
        && state.selected.iter().all(|&i| mission.objects.get(i).is_some_and(|o| {
            o.class == class::CASTLE && o.civilization == 1 && mission.commands_at(i)
        }))
    {
        result.insert(0, Command {
            order: "hybrid_recruit_griffin".into(),
            icon: skin.orders.get("e_footman","img").and_then(|s| s.trim().parse().ok()).unwrap_or(0),
            label: "Rekrutuj gryfa".into(),
            hotkey: String::new(),
            cost: Some("100 zlota / 100 zywnosci / 20 s".into()),
            unavailable: None, submenu: None,
        });
    }
    // HYBRID-TEST03: explicit command, visible first on a single friendly griffin.''', "recruit HUD")
write(hud,s)
print("Griffin integration staged.")
