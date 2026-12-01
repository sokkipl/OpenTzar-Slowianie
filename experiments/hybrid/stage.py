#!/usr/bin/env python3
"""Stage HYBRID-TEST01 on an extracted TEST20.3 tree. No public-channel changes."""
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
'''            && !(req.order == "hybrid_flight" && o.class == class::FOOTMAN)
            && !c.permitted(&req.order, &o, lib)''', "flight permission")
s = replace_once(s, '                "sl_eye" | "stop" | "stand_ground" | "hold_steady" => {',
'''                "hybrid_flight" if !script && o.class == class::FOOTMAN => {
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
s = replace_once(s, "    result\n}\nfn pages(count: usize)", '''    // HYBRID-TEST02: explicit command, visible first on a single friendly footman.
    if state.command_menu.is_none()
        && let [i] = state.selected[..]
        && let Some(o) = mission.objects.get(i)
        && o.class == class::FOOTMAN && mission.commands_at(i)
    {
        let remaining = mission.simulation.as_ref().and_then(|sim| {
            o.hybrid_due.map(|due| due.saturating_sub(sim.ticks).div_ceil(20))
        });
        let cmd = Command {
            order: "hybrid_flight".into(),
            icon: skin.orders.get("move", "img").and_then(|s| s.trim().parse().ok()).unwrap_or(0),
            label: remaining.map_or_else(|| "LOT - 60 s".into(), |n| format!("LOT AKTYWNY - {n} s")),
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
