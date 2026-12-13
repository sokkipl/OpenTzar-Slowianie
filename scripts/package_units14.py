"""Preserve non-unit files from the verified public installation."""
from pathlib import Path
import hashlib,json,zipfile,re
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
assert prior['channel']=='PUBLICZNY' and prior['version']=='WMP-1.6.1'
assert sha(Path('previous.zip').read_bytes())==prior['full_sha256']
root=Path('build-editor/src')
exe=(root/'target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'ot_formation_drill',b'OT_FPS_DIAG'))
paths=re.findall(r'\("([^"]+)",\s*include_bytes!',(root/'src/runtime_art.rs').read_text('utf8'))
assert len(paths)==len(set(paths))
icons=['art/army/'+n+'.png' for n in 'tribal slinger shieldman rider lancer retainer heavyhorse javelin watcher'.split()]
icons+=['art/chram/icon_'+n+'.png' for n in 'priest mage leszy wolf boar'.split()]
icons+=['art/army/eye.png','art/chram/icon_roots.png']
with zipfile.ZipFile('scripts/slavic14.zip') as patch:
    changed={n for n in patch.namelist() if not n.endswith('.rs')}
    for n in changed: assert (root/n).read_bytes()==patch.read(n)
assert 'src/army/tribal.ini' in changed and 'include_bytes!("army/tribal.ini")' in (root/'src/army.rs').read_text('utf8')
changed.remove('src/army/tribal.ini')
assert changed.issubset(paths) and set(icons).issubset(paths)
updates={'src/'+n:(root/n).read_bytes() for n in changed.union(icons)}
updates['OpenTzar.exe']=exe
with zipfile.ZipFile('previous.zip') as z,zipfile.ZipFile('OpenTzar_WMP_1_6_2_Windows_x64.zip','w',8) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    assert all('src/'+p in entries or 'src/'+p in updates for p in paths)
    for n in entries:
        data=z.read(n)
        assert sha(data)==prior['files'][n]
        out.writestr(n,updates.pop(n,data))
    for n,data in updates.items(): out.writestr(n,data)
