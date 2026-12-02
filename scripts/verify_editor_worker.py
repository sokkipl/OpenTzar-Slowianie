"""Verify the exact B3.2 worker assets and add a focused Rust regression.
Only checks the already patched disposable build tree; no original game writes."""
from pathlib import Path
import hashlib,json,sys
root,patch=map(Path,sys.argv[1:3])
manifest=json.loads((patch/'manifest.json').read_text(encoding='utf-8'))
rows=manifest['sheets']
assert len(rows)==16
for r in rows:
    data=(root/'art/slavs/peon'/f"{r['state']}.rle").read_bytes()
    assert hashlib.sha256(data).hexdigest()==r['sha256']
assert (root/'src/slavic-peon-layout.ini').read_bytes()==(patch/'slavic-peon-layout.ini').read_bytes()
world=(root/'src/world.rs').read_text(encoding='utf-8')
assert 'o.civilization == SLAVS && o.class == class::PEON' in world
assert 'let slavic_peon_section = format!("sl_{section}");' in world
assert 'o.civilization == 1 && crate::europe::ready()' in world
assets=(root/'src/assets.rs').read_text(encoding='utf-8')
assert assets.count('crate::europe::slavic_peon_picture(name)')==2
path=root/'src/europe.rs'
code=path.read_text(encoding='utf-8')
assert 'fn editor_b32_peon_namespace' not in code
checks='\n'.join('        assert_eq!(super::slavic_peon_picture("IMAGES/SL_PEON/'+r['state'].upper()+'.RLE").unwrap(), include_bytes!("../art/slavs/peon/'+r['state']+'.rle").as_slice());' for r in rows)
path.write_text(code+'\n#[cfg(test)]\nmod editor_b32_tests {\n    #[test]\n    fn editor_b32_peon_namespace(){\n'+checks+'\n        assert!(super::slavic_peon_picture("IMAGES/E_PEON.RLE").is_none());\n        assert!(super::slavic_peon_picture("IMAGES/SL_PEON/UNKNOWN.RLE").is_none());\n    }\n}\n',encoding='utf-8')
print("B3.2: all sixteen embedded sheets and independent namespace verified.")
