"""Add read-only timing probes after applying the published TEST3 FPS DIAG patch."""
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1])


def edit(name, old, new, count=1):
    path = root / name
    body = path.read_text(encoding="utf-8")
    if body.count(old) != count:
        raise SystemExit(f"FPS DIAG2: expected {count} marker(s) in {name}, found {body.count(old)}")
    path.write_text(body.replace(old, new), encoding="utf-8")


app = "src/fps_diag.rs"
edit(app, "const PERIOD: Duration", "const STAGES: usize = 14;\nconst PERIOD: Duration")
edit(app, "[Stat::ZERO; 4]", "[Stat::ZERO; STAGES]", 4)
edit(app, "struct Samples([Stat; 4]);", "struct Samples([Stat; STAGES]);")
edit(app, "stats: [Stat; 4]", "stats: [Stat; STAGES]")
edit(app, "    Minimap = 3,", """    Minimap = 3,
    App = 4,
    Scene = 5,
    SoftFog = 6,
    Pacing = 7,
    RenderSchedule = 8,
    RenderSystem = 9,
    RenderGraph = 10,
    Acquire = 11,
    Submit = 12,
    Present = 13,""")
edit(app, '["frame", "simulation", "fog", "minimap"]', '''[
        "frame", "simulation", "fog", "minimap", "app_main", "scene", "soft_fog",
        "frame_pacing", "render_schedule", "render_system", "render_graph",
        "swap_acquire", "queue_submit", "swap_present",
    ]''')
edit(app, '''            if let Ok(mut samples) = SAMPLES.lock() {
                samples.0[stage as usize].add(elapsed);
            }''', '            record_stage(stage, elapsed);')
edit(app, '#[derive(Default)]\npub struct FrameWindow', '''pub fn record_stage(stage: Stage, elapsed: Duration) {
    if let Ok(mut samples) = SAMPLES.lock() {
        samples.0[stage as usize].add(elapsed);
    }
}

#[derive(Default)]
pub struct FrameWindow''')
edit(app, 'open("FPS_TEST3.log")', 'open("FPS_TEST3_RENDER.log")')
edit(app, '        stats[2].add(Duration::from_millis(100));', '''        stats[2].add(Duration::from_millis(100));
        stats[Stage::Acquire as usize].add(Duration::from_millis(25));''')
edit(app, '        assert!(s.contains("minimap_n=0 minimap_total_ms=0.00"));', '''        assert!(s.contains("minimap_n=0 minimap_total_ms=0.00"));
        assert!(s.contains("swap_acquire_n=1 swap_acquire_total_ms=25.00"));
        assert!(s.contains("swap_present_n=0 swap_present_total_ms=0.00"));''')

frontend = "src/frontend/mod.rs"
edit(frontend, "            .add_systems(Last, fps_diag_frame)", """            .init_resource::<FpsDiagMain>()
            .add_systems(First, fps_diag_begin)
            .add_systems(Last, fps_diag_frame.after(pace_frame))""")
edit(frontend, "fn fps_diag_frame(", '''#[derive(Resource, Default)]
struct FpsDiagMain(Option<Instant>);

fn fps_diag_begin(mut start: ResMut<FpsDiagMain>) {
    if retzar::fps_diag::enabled() {
        bevy::render::ot_fps_diag::install(fps_diag_render_sample);
        start.0 = Some(Instant::now());
    }
}

fn fps_diag_render_sample(stage: bevy::render::ot_fps_diag::Stage, duration: Duration) {
    use bevy::render::ot_fps_diag::Stage as RenderStage;
    use retzar::fps_diag::Stage as AppStage;
    let stage = match stage {
        RenderStage::Schedule => AppStage::RenderSchedule,
        RenderStage::RenderSystem => AppStage::RenderSystem,
        RenderStage::Graph => AppStage::RenderGraph,
        RenderStage::Acquire => AppStage::Acquire,
        RenderStage::Submit => AppStage::Submit,
        RenderStage::Present => AppStage::Present,
    };
    retzar::fps_diag::record_stage(stage, duration);
}

fn fps_diag_frame(''')
edit(frontend, "    mut samples: Local<retzar::fps_diag::FrameWindow>,",
      "    mut samples: Local<retzar::fps_diag::FrameWindow>,\n    mut start: ResMut<FpsDiagMain>,")
edit(frontend, "    samples.record(map, time.delta());", """    if let Some(start) = start.0.take() {
        retzar::fps_diag::record_stage(retzar::fps_diag::Stage::App, start.elapsed());
    }
    samples.record(map, time.delta());""")
edit(frontend, "        std::thread::sleep(wait);", "        let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Pacing);\n        std::thread::sleep(wait);")
marker = "    // Like the original, the scene stands still while the game is in the background."
edit(frontend, marker, "    let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Scene);\n" + marker)
marker = "    let surface = Surface::of(&window);\n    let scene = loaded.scene.is_some();"
edit(frontend, marker, "    let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Scene);\n" + marker)
for name in ("effects", "lightning", "living"):
    marker = "pub fn update(world: &mut World) {"
    edit(f"src/frontend/{name}.rs", marker, marker + "\n    let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Scene);")
marker = "    let Some(scene) = loaded.scene.as_mut() else {"
edit("src/frontend/environment.rs", marker, "    let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::Scene);\n" + marker)
marker = "    let Ok((camera, target, projection, transform, mut color)) = map.single_mut() else {"
edit("src/frontend/soft_fog.rs", marker, "    let _fps = retzar::fps_diag::span(retzar::fps_diag::Stage::SoftFog);\n" + marker)

bevy = "vendor/bevy_render/src/"
shutil.copyfile(Path(__file__).with_name("render_diag.rs"), root / (bevy + "ot_fps_diag.rs"))
edit(bevy + "lib.rs", "pub mod batching;", "pub mod batching;\npub mod ot_fps_diag;")
marker = "fn run_render_schedule(world: &mut World) {"
edit(bevy + "lib.rs", marker, marker + "\n    let _ot_fps = crate::ot_fps_diag::span(crate::ot_fps_diag::Stage::Schedule);")
edit(bevy + "renderer/mod.rs", "    world.run_schedule(RenderGraph);", """    let _ot_fps = crate::ot_fps_diag::span(crate::ot_fps_diag::Stage::RenderSystem);
    crate::ot_fps_diag::measure(crate::ot_fps_diag::Stage::Graph, || world.run_schedule(RenderGraph));""")
edit(bevy + "renderer/mod.rs", "        render_queue.submit([encoder.finish()]);",
     "        crate::ot_fps_diag::measure(crate::ot_fps_diag::Stage::Submit, || render_queue.submit([encoder.finish()]));")
edit(bevy + "renderer/render_context.rs", "            self.queue.submit(buffers);",
     "            crate::ot_fps_diag::measure(crate::ot_fps_diag::Stage::Submit, || self.queue.submit(buffers));")
edit(bevy + "view/window/mod.rs", "            surface_texture.present(queue);",
     "            crate::ot_fps_diag::measure(crate::ot_fps_diag::Stage::Present, || surface_texture.present(queue));")
edit(bevy + "view/window/mod.rs", "match surface.get_current_texture() {",
     "match crate::ot_fps_diag::measure(crate::ot_fps_diag::Stage::Acquire, || surface.get_current_texture()) {", 2)
