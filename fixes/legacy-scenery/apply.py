"""Keep static terrain sprites outside the legacy viewport out of frustum work."""
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1])

def edit(file, old, new):
    path = root / file
    body = path.read_text(encoding="utf-8")
    n = body.count(old)
    if n != 1:
        raise SystemExit(f"Legacy scenery: expected one anchor in {file}, got {n}")
    path.write_text(body.replace(old, new), encoding="utf-8")

frontend = "src/frontend/mod.rs"
scene = "src/frontend/scene.rs"
shutil.copyfile(Path(__file__).with_name("chunk_bounds.rs"), root / "src/frontend/chunk_bounds.rs")
edit(frontend, "mod coast_window;", "mod chunk_bounds;\nmod coast_window;")
edit(frontend, "                        filters::update,\n                        crt::sync,",
     "                        filters::update,\n                        update_legacy_scenery,\n                        crt::sync,")
edit(frontend, "/// The monitor showing the window", """/// Chunk parents gate only inherited visibility. Each tree keeps its
/// individual hidden state when it is felled or depleted.
fn update_legacy_scenery(
    legacy: Option<Res<LegacyGlCoast>>,
    window: Single<&Window, With<PrimaryWindow>>,
    view: Res<MapView>,
    mut loaded: ResMut<Loaded>,
    mut visibility: Query<&mut Visibility>,
) {
    if legacy.is_none() {
        return;
    }
    let Some(scene) = loaded.scene.as_mut() else { return };
    let surface = Surface::of(&window);
    let half = surface.physical * (0.5 * view.scale / surface.dpi);
    let center = view.snapped(surface);
    if !half.is_finite() || !center.is_finite() {
        return;
    }
    // Same physical window as the map camera. The pad includes filter borders
    // and subpixel snapping, at all supported zoom and DPI settings.
    let window = coast_window::Bounds::viewport(center.to_array(), half.to_array());
    for block in &mut scene.legacy_scenery {
        let visible = chunk_bounds::intersects(block.rect, window.min, window.max);
        if block.visible != visible && let Ok(mut state) = visibility.get_mut(block.parent) {
            *state = if visible { Visibility::Inherited } else { Visibility::Hidden };
            block.visible = visible;
        }
    }
}

/// The monitor showing the window""")
edit(scene, "pub struct Scene {", """pub struct Scene {
    pub(super) legacy_scenery: Vec<SceneryBlock>,""")
edit(scene, "/// A mission on screen and every GPU resource it owns.", """pub(super) struct SceneryBlock {
    pub parent: Entity,
    pub rect: [f32; 4],
    pub visible: bool,
}

/// A mission on screen and every GPU resource it owns.""")
edit(scene, "    let mut sprite_animations = Vec::new();", """    let legacy_scenery = world.contains_resource::<super::LegacyGlCoast>();
    let mut scenery_blocks = std::collections::BTreeMap::new();
    let mut sprite_animations = Vec::new();""")
edit(scene, "        entities.push(entity);\n        entities_by_visual.push(entity);", """        entities.push(entity);
        entities_by_visual.push(entity);
        // Only the static sprites from add_trees/add_cliffs have no mission
        // object and no animation. Actors, water and fog retain their paths.
        if legacy_scenery && v.object == usize::MAX && v.animation.is_none() {
            use super::chunk_bounds;
            let rect = chunk_bounds::sprite_rect(v.top_left, size.to_array());
            let block = scenery_blocks.entry(chunk_bounds::chunk(v.footprint))
                .and_modify(|b: &mut SceneryBlock| b.rect = chunk_bounds::union(b.rect, rect))
                .or_insert_with(|| SceneryBlock {
                    parent: world.spawn((Transform::IDENTITY, Visibility::Hidden)).id(),
                    rect,
                    visible: false,
                });
            world.entity_mut(entity).insert(ChildOf(block.parent));
        }""")
edit(scene, "    let mut scene = Scene {\n        grid:", """    let legacy_scenery: Vec<_> = scenery_blocks.into_values().collect();
    // List the parents after their children for deterministic scene teardown.
    entities.extend(legacy_scenery.iter().map(|block| block.parent));
    let mut scene = Scene {
        legacy_scenery,
        grid:""")
