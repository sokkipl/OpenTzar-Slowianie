"""Install after the pinned Windows overlays, independent of git autocrlf."""
from pathlib import Path
import subprocess,sys,tempfile
base=Path(sys.argv[1]).resolve()/'src'
here=Path(__file__).resolve().parent
body=(base/'simulation.rs').read_text(encoding='utf8')
start=body.index('    pub fn refresh_visibility(')
end=body.index('    pub fn visible(',start)
reference=body[start:end].replace('pub fn refresh_visibility(', 'pub(crate) fn reference_visibility(')
(base/'turbo_reference.rs').write_text('impl Simulation {\n'+reference+'}\n',encoding='utf8')
tests=base/'gameplay/formation_drill_tests.rs'
with tests.open('a',encoding='utf8') as f:
    f.write((here/'turbo_tests.rs').read_text(encoding='utf8'))
patch=(here/'turbo.patch').read_text(encoding='utf8')
# Apply outside the containing git checkout (git apply can silently skip nested paths).
with tempfile.TemporaryDirectory() as td:
    dest=Path(td).resolve()
    files=[line[6:] for line in patch.splitlines() if line.startswith('--- a/')]
    assert len(files)==8
    for name in files:
        assert (dest/name).resolve().is_relative_to(dest)
        (dest/name).parent.mkdir(exist_ok=True,parents=True)
        (dest/name).write_bytes((base/name).read_text(encoding='utf8').encode())
    subprocess.run(['git','apply','--no-index','-'],cwd=td,input=patch.encode(),check=True)
    for name in files:
        data=(dest/name).read_bytes()
        assert data!=(base/name).read_text(encoding='utf8').encode(),name
        (base/name).write_bytes(data)
hud=base/'hud.rs'
s=hud.read_text(encoding='utf8')
start=s.index('        let left_tall = art("SCREEN 1024 LEFT")?;')
end=s.index('        let clock = art("DAYNIGHT")?;',start)
s=s[:start]+s[end:]
anchor='        if clock.width < 36'
assert s.count(anchor)==1
# Only absent or incompatible optional artwork uses the fallback. Preserve
# read/decode errors when the file is present but corrupt.
s=s.replace(anchor,'''        let panel = |name: &str| -> Result<Option<Bitmap>> {
            if a.contains(&format!("IMAGES/SCREENS/S_VIEW/{name}.BMP")) {
                Ok(Some(art(name)?))
            } else {
                Ok(None)
            }
        };
        let left_tall = compatible_panel(panel("SCREEN 1024 LEFT")?, &left, true);
        let right_tall = compatible_panel(panel("SCREEN 1024 RIGHT")?, &right, false);
'''+anchor)
hud.write_text(s+(here/'hud_compat.rs').read_text(encoding='utf8'),encoding='utf8')
