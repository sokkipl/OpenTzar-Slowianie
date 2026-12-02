"""Add opt-in timing probes to the already assembled Legacy GPU TEST3 tree."""
from pathlib import Path
import shutil
import sys

src = Path(sys.argv[1]) / "src"


def edit(file, old, new):
    path = src / file
    body = path.read_text(encoding="utf-8")
    if body.count(old) != 1:
        raise SystemExit(f"FPS DIAG: expected exactly one marker in {file}")
    path.write_text(body.replace(old, new), encoding="utf-8")


edit("lib.rs", "pub mod gameplay;", "pub mod gameplay;\npub mod fps_diag;")
shutil.copyfile(Path(__file__).with_name("fps_diag.rs"), src / "fps_diag.rs")
old = "    pub fn refresh_visibility(&mut self, mission: &MissionWorld, diplomacy: Option<&[u32]>) {"
edit("simulation.rs", old, old + "\n        let _fps = crate::fps_diag::span(crate::fps_diag::Stage::Fog);")

marker = """                let speed = sim.speed;
                retzar::gameplay::advance_with_diplomacy("""
edit("frontend/gameplay.rs", marker, """                let speed = sim.speed;
                let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Simulation);
                retzar::gameplay::advance_with_diplomacy(""")

marker = """    if state.key != Some(key) {
        let mut image = rgba_image(minimap_image("""
edit("frontend/mission.rs", marker, """    if state.key != Some(key) {
        let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Minimap);
        let mut image = rgba_image(minimap_image(""")

marker = "            .add_systems(Startup, setup)"
edit("frontend/mod.rs", marker, marker + "\n            .add_systems(Last, fps_diag_frame)")
marker = "fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {"
edit("frontend/mod.rs", marker, """fn fps_diag_frame(
    loaded: Res<Loaded>,
    mode: Res<State<Mode>>,
    time: Res<Time<bevy::time::Real>>,
    mut samples: Local<retzar::fps_diag::FrameWindow>,
) {
    if !retzar::fps_diag::enabled() {
        return;
    }
    let map = if *mode.get() == Mode::Mission {
        loaded.scene.as_ref().and_then(|scene| {
            scene.mission.simulation.as_ref().map(|_| (loaded.generation, scene.side))
        })
    } else {
        None
    };
    samples.record(map, time.delta());
}

""" + marker)
