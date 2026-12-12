"""Inject an A/B switch only in a disposable copy for a headless measurement."""
from pathlib import Path
src=Path('build-editor/src/src')
sim=src/'simulation.rs'
s=sim.read_text()
anchor='    pub fn refresh_visibility(&mut self, mission: &MissionWorld, diplomacy: Option<&[u32]>) {'
assert s.count(anchor)==1
s=s.replace(anchor,anchor+'''
        if BASELINE.load(std::sync::atomic::Ordering::Relaxed) {
            return self.reference_visibility(mission,diplomacy);
        }''')
sim.write_text(s+'\npub static BASELINE: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);\n')
move=src/'gameplay/movement.rs'
s=move.read_text()
# Full-grid cross-checks run separately on the actual candidate, never time them.
a=s.index('pub(super) fn refresh(')
b=s.index('pub(super) fn ensure(',a)
frag=s[a:b].replace('#[cfg(test)]','#[cfg(any())]')
frag=frag.replace('let recycled = std::mem::take(&mut sim.gameplay.pathing.cells);',"""let recycled = if crate::simulation::BASELINE.load(std::sync::atomic::Ordering::Relaxed) {
        Cells::default()
    } else { std::mem::take(&mut sim.gameplay.pathing.cells) };""")
s=s[:a]+frag+s[b:]
a=s.index('    cells.side = fixed.cells.side;')
b=s.index('    let mut marked =',a)
s=s[:a]+"""    if crate::simulation::BASELINE.load(std::sync::atomic::Ordering::Relaxed) {
        cells=fixed.cells.clone();
    } else {
"""+s[a:b]+"    }\n"+s[b:]
move.write_text(s)
sim.write_text(sim.read_text().replace('#[cfg(test)]\ninclude!("turbo_reference.rs");','include!("turbo_reference.rs");'))
p=src/'bin/retzar-arena.rs'
s=p.read_text().replace('let source = root();','let source = std::env::current_dir()?;')
s=s.replace('let mut mission = opened.mission;', '''let mut mission = opened.mission;
    mission.game_rules.no_fog = std::env::var_os("NO_FOG").is_some();
    mission.game_rules.explored = std::env::var_os("EXPLORED").is_some();''')
s=s.replace('Duration::from_secs(1),\n        10,','Duration::from_millis(100),\n        100,')
s=s.replace('    let start = Instant::now();','''    println!("rules {:?} initial {} AI {}",w.mission.game_rules,w.mission.objects.len(),w.sim.gameplay.ai.players.len());
    let start = Instant::now();''')
s=s.replace('    report.seconds = start.elapsed().as_secs_f64();','''    report.seconds = start.elapsed().as_secs_f64();
    println!("seconds={:.6} ticks={} objects={} state={}",report.seconds,w.sim.ticks,w.mission.objects.len(),blake3::hash(&state(&w)));''')
s=s.replace('fn main() -> Result<()> {','''fn main() -> Result<()> {
    retzar::simulation::BASELINE.store(std::env::var_os("OLD").is_some(),Ordering::Relaxed);''')
p.write_text(s)
# Optional test of both panel fallbacks using a disposable in-memory overlay.
hud=src/'hud.rs'
s=hud.read_text()
needle='            if a.contains(&format!("IMAGES/SCREENS/S_VIEW/{name}.BMP")) {'
assert s.count(needle)==1
s=s.replace(needle,'''            if std::env::var_os("OT_TEST_PANEL").is_some() {
                if name.ends_with("LEFT") {return Ok(None);}
                return Ok(Some(right.clone()));
            }
'''+needle)
hud.write_text(s)
s=p.read_text()
needle='    let catalog = Arc::new(ScenarioCatalog::load(&source)?);'
assert s.count(needle)==1
p.write_text(s.replace(needle,'''    for name in ["SCREEN 800 LEFT","SCREEN 800 RIGHT","SCREEN 1024 LEFT","SCREEN 1024 RIGHT"] {
        let path=format!("IMAGES/SCREENS/S_VIEW/{name}.BMP");
        if assets.contains(&path) {
            let b=retzar::bitmap::Bitmap::decode(&assets.get(&path)?,true)?;
            println!("{} {}x{}",name,b.width,b.height);
        }
    }
    let _skin=retzar::hud::HudSkin::load(&assets)?;
    println!("HUD loaded with fallback test={}",std::env::var_os("OT_TEST_PANEL").is_some());
'''+needle))
