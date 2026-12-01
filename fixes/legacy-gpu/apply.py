#!/usr/bin/env python3
"""Apply a Windows-only renderer compatibility patch to the assembled source."""
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
cargo = root / "Cargo.toml"
frontend = root / "src/frontend/mod.rs"
ct = cargo.read_text(encoding="utf-8")
ft = frontend.read_text(encoding="utf-8")
if 'version = "=30.0.1"' not in ct or 'version = "=0.20.0"' not in ct:
    raise SystemExit("Unexpected wgpu/Bevy version; review before patching")
dep = 'wgpu = { version = "=30.0.1", optional = true, default-features = false, features = ["gles"] }\n'
header = "[target.'cfg(windows)'.dependencies]"
if dep.strip() in ct:
    raise SystemExit("GLES dependency already present")
if header in ct:
    start = ct.index(header) + len(header)
    end = ct.find("\n[", start)
    section = ct[start:end if end != -1 else len(ct)]
    if re.search(r"(?m)^\s*wgpu\s*=", section):
        raise SystemExit("Existing Windows wgpu dependency; review manually")
    ct = ct[:start] + "\n" + dep + ct[start:]
else:
    marker = "[[bin]]"
    if marker not in ct:
        raise SystemExit("Missing Cargo insertion anchor")
    ct = ct.replace(marker, "# Windows: OpenGL ES via ANGLE, alongside the normal Vulkan backend.\n" + header + "\n" + dep + "\n" + marker, 1)
m = re.search(r"(?m)^fn graphics_settings\(\) -> Result<WgpuSettings> \{\n[\s\S]*?^\}", ft)
if not m or not all(x in m.group() for x in ("Backends::VULKAN", "enumerate_adapters", "memory_hints: MemoryHints::Performance")):
    raise SystemExit("Unexpected renderer initialization; review before patching")
old = m.group()
# Keep the original function, byte-for-byte, on non-Windows platforms.
new = """#[cfg(not(windows))]
""" + old + """

// Windows: try Vulkan first, then OpenGL ES via ANGLE. A forced backend
// is useful for QA and never silently falls back to another backend.
#[cfg(windows)]
fn graphics_settings() -> Result<WgpuSettings> {
    let choice = std::env::var("OT_RENDERER").unwrap_or_else(|_| "auto".into());
    let candidates: &[Backends] = match choice.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => &[Backends::VULKAN, Backends::GL],
        "vulkan" => &[Backends::VULKAN],
        "opengl" | "gl" | "angle" => &[Backends::GL],
        _ => return Err(format!("Invalid OT_RENDERER={choice}; use auto, vulkan or opengl.").into()),
    };
    let mut flags = InstanceFlags::default();
    if !cfg!(debug_assertions) {
        flags.remove(InstanceFlags::VALIDATION_INDIRECT_CALL);
    }
    let flags = flags.with_env();
    for &backends in candidates {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapters = bevy::tasks::block_on(instance.enumerate_adapters(backends));
        if adapters.is_empty() {
            continue;
        }
        let name = if backends == Backends::GL { "OpenGL ES / ANGLE" } else { "Vulkan" };
        eprintln!("OpenTzar renderer candidate: {name}");
        return Ok(WgpuSettings {
            backends: Some(backends),
            power_preference: PowerPreference::HighPerformance,
            instance_flags: flags,
            memory_hints: MemoryHints::Performance,
            ..default()
        });
    }
    Err(format!(
        "OpenTzar: no compatible graphics adapter for OT_RENDERER={choice}. \\
         Vulkan requires a compatible driver. OpenGL ES on Windows requires \\
         compatible 64-bit ANGLE libraries (libEGL.dll and libGLESv2.dll) and a supported driver."
    ).into())
}"""
ft = ft[:m.start()] + new + ft[m.end():]
ft = ft.replace("/// The renderer: Metal on macOS, Vulkan elsewhere, on the most capable GPU.", "/// The standard non-Windows renderer: Metal on macOS, Vulkan elsewhere.", 1)
# TEST2: keep the GL context out of competing pipeline compiler threads
# and out of the pipelined render/main-world overlap. Vulkan is unchanged.
marker = "    let graphics = graphics_settings()?;"
if ft.count(marker) != 1:
    raise SystemExit("Unexpected graphics settings call")
ft = ft.replace(marker, marker + "\n    let legacy_gl = graphics.backends == Some(Backends::GL);", 1)
pattern = r"(?m)^        \.add_plugins\(\n            DefaultPlugins\n([\s\S]*?)^        \);"
match = re.search(pattern, ft)
if not match or "render_creation: RenderCreation::Automatic(Box::new(graphics))," not in match.group(1):
    raise SystemExit("Unexpected default plugin group")
group = match.group(1).replace("render_creation: RenderCreation::Automatic(Box::new(graphics)),", "render_creation: RenderCreation::Automatic(Box::new(graphics)),\n                    synchronous_pipeline_compilation: legacy_gl,", 1)
ft = ft[:match.start()] + "        ;\n    let plugins = DefaultPlugins\n" + group.rstrip().rstrip(",") + ";\n    if legacy_gl {\n        app.add_plugins(plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>());\n    } else {\n        app.add_plugins(plugins);\n    }" + ft[match.end():]
# TEST3: the Bevy main render textures request optional alternate sRGB
# views even on hardware that cannot create them. Keep the actual texture
# format unchanged; only omit the optional alternate view on downlevel GL.
view = root / "vendor/bevy_render/src/view/mod.rs"
vt = view.read_text(encoding="utf-8")
start = vt.index("pub fn prepare_view_targets(")
end = vt.index("label: Some(\"main_texture_a\")", start)
prefix = vt[start:end]
param = "    render_device: Res<RenderDevice>,"
if prefix.count(param) != 1:
    raise SystemExit("Unexpected Bevy view target system signature")
prefix = prefix.replace(param, param + "\n    render_adapter: Res<crate::renderer::RenderAdapter>,", 1)
pattern = r"view_formats: match main_texture_format \{\s*TextureFormat::Bgra8Unorm => &\[TextureFormat::Bgra8UnormSrgb\],\s*TextureFormat::Rgba8Unorm => &\[TextureFormat::Rgba8UnormSrgb\],\s*_ => &\[\],\s*\},"
replacement = """view_formats: if render_adapter.get_info().backend == wgpu::Backend::Gl
                    && !render_adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::VIEW_FORMATS)
                {
                    &[]
                } else {
                    match main_texture_format {
                        TextureFormat::Bgra8Unorm => &[TextureFormat::Bgra8UnormSrgb],
                        TextureFormat::Rgba8Unorm => &[TextureFormat::Rgba8UnormSrgb],
                        _ => &[],
                    }
                },"""
prefix, count = re.subn(pattern, replacement, prefix)
if count != 1:
    raise SystemExit("Unexpected main texture view format declaration")
vt = vt[:start] + prefix + vt[end:]
view.write_text(vt, encoding="utf-8")
print("TEST3: conditional alternate texture views applied")
cargo.write_text(ct, encoding="utf-8")
frontend.write_text(ft, encoding="utf-8")
print("Legacy GPU patch applied to", root)
