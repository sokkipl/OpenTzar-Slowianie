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
with (src/'gameplay/formation_drill_tests.rs').open('a') as f:
    f.write(Path('diagnostics/turbo/bench.rs').read_text())
