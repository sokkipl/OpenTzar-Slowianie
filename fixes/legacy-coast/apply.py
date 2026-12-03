"""Scope legacy GL coast-mesh updates to visible and nearby terrain."""
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1])

def edit(file, old, new):
    path = root / file
    body = path.read_text(encoding="utf-8")
    if body.count(old) != 1:
        raise SystemExit(f"Legacy coast: expected one anchor in {file}, got {body.count(old)}")
    path.write_text(body.replace(old, new), encoding="utf-8")

frontend = "src/frontend/mod.rs"
scene = "src/frontend/scene.rs"
shutil.copyfile(Path(__file__).with_name("coast_window.rs"), root / "src/frontend/coast_window.rs")
edit(frontend, "mod crt;", "mod coast_window;\nmod crt;")
edit(frontend, "    if legacy_gl {\n        app.add_plugins", "    if legacy_gl {\n        app.insert_resource(LegacyGlCoast);\n        app.add_plugins")
edit(frontend, "fn animate(\n    time: Res<Time>,", """#[derive(Resource)]
struct LegacyGlCoast;

fn animate(
    time: Res<Time>,
    legacy_coast: Option<Res<LegacyGlCoast>>,
    view: Res<MapView>,""")
edit(frontend, "        scene::animate(&time, scene, &mut materials, &mut meshes, &mut sprites);", """        let coast_view = legacy_coast.is_some().then(|| {
            let surface = Surface::of(&window);
            coast_window::Bounds::viewport(
                view.snapped(surface).to_array(),
                (surface.physical * (0.5 * view.scale / surface.dpi)).to_array(),
            )
        });
        scene::animate(&time, scene, &mut materials, &mut meshes, &mut sprites, coast_view);""")
edit(scene, """        &mut sprites,
    );""", """        &mut sprites,
        None, // Initial visual refresh is not restricted to the camera.
    );""")
edit(scene, "use super::gpu_image;", "use super::{coast_window::{Bounds, needs_tick}, gpu_image};")
edit(scene, "    pub tiles: Vec<scene::WaterTile>,", """    pub tiles: Vec<scene::WaterTile>,
    bounds: Bounds,
    last_tick: Option<u64>,""")
edit(scene, "        let normals = vec![[0., 0., 1.]; b.positions.len()];", """        let coast_bounds = (!b.animations.is_empty()).then(|| Bounds::from_vertices(b.origin, &b.positions));
        let normals = vec![[0., 0., 1.]; b.positions.len()];""")
edit(scene, """        if !b.animations.is_empty() {
            water_meshes.push(WaterMesh {
                mesh: h.clone(),
                tiles: b.animations,
            });
        }""", """        if let Some(bounds) = coast_bounds {
            water_meshes.push(WaterMesh {
                mesh: h.clone(),
                tiles: b.animations,
                bounds,
                last_tick: None,
            });
        }""")
edit(scene, "    sprites: &mut Query<(&mut Sprite, &mut Transform)>,\n) {\n    let before", """    sprites: &mut Query<(&mut Sprite, &mut Transform)>,
    coast_view: Option<Bounds>,
) {
    let before""")
edit(scene, "    let tick = ms / 250;", """    let tick = ms / 250;
    let update_coast = coast_view.is_some() || tick != scene.water_tick;""")
edit(scene, """        for a in &scene.water_meshes {
            if let Some(mut mesh) = meshes.get_mut(&a.mesh)
                && let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
                    mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
            {
                for tile in &a.tiles {
                    uv[tile.vertex..tile.vertex + 4].copy_from_slice(&tile.uv[tile.frame(tick)]);
                }
            }
        }
        scene.water_tick = tick;
    }""", """        scene.water_tick = tick;
    }
    for a in scene.water_meshes.iter_mut().filter(|_| update_coast) {
        if !needs_tick(a.bounds, coast_view, a.last_tick, tick) {
            continue;
        }
        use bevy::mesh::VertexAttributeValues::Float32x2;
        // A mutable asset fetch alone marks the whole mesh modified. On GL,
        // skip identical UVs too, to avoid a full extract and GPU upload.
        let needs_upload = coast_view.is_none() || matches!(
            meshes.get(&a.mesh).and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_UV_0)),
            Some(Float32x2(uv)) if a.tiles.iter().any(|tile| {
                uv[tile.vertex..tile.vertex + 4] != tile.uv[tile.frame(tick)][..]
            })
        );
        if needs_upload
            && let Some(mut mesh) = meshes.get_mut(&a.mesh)
            && let Some(Float32x2(uv)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            for tile in &a.tiles {
                uv[tile.vertex..tile.vertex + 4].copy_from_slice(&tile.uv[tile.frame(tick)]);
            }
        }
        a.last_tick = Some(tick);
    }""")
print("Legacy GL coast: skip offscreen and unchanged UV uploads")
