"""Only the test fixture reads assets from the running directory instead of the CI checkout."""
from pathlib import Path
p=Path("build-editor/src/src/gameplay.rs")
s=p.read_text()
a=s.index('        let root = ',s.index('pub(super) fn setup(civ: u8)'))
b=s.index('        let assets = GameAssets::open(root)',a)
assert 'CARGO_MANIFEST_DIR' in s[a:b] and b-a<200
p.write_text(s[:a]+'        let root = std::path::Path::new(".");\n'+s[b:])
