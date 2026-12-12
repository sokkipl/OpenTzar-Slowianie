"""Rebuild on verified WMP 1.6. Only the engine and ANGLE files change."""
from pathlib import Path
import json, zipfile, hashlib
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert prior["channel"]=="PUBLICZNY" and prior["version"]=="WMP-1.6"
assert sha(Path("previous.zip").read_bytes())==prior["full_sha256"]
assert sha(Path("angle.zip").read_bytes())=="e57ac5ce6fb20f24dde931b96ade3ddfbbb7518a52cf17811d996a97de6b7ef9"
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'ot_formation_drill',b'OT_FPS_DIAG'))
with zipfile.ZipFile("angle.zip") as a:
    added={n:a.read('bin/'+n) for n in ('libEGL.dll','libGLESv2.dll')}
    assert sha(added['libEGL.dll'])=='c2c818f0af637798f40d87902884b7a28be1ddedcef7b34bd3d1550da858c24d'
    assert sha(added['libGLESv2.dll'])=='bbc6f86fb2793372bce0d898dae8a239a0a51b290bf7666657c0e278587b8fe6'
    added['ANGLE-LICENSE.txt']=a.read('LICENSE')
    added['ANGLE-BUILD.txt']=a.read('BUILD_INFO.txt')
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile('OpenTzar_WMP_1_6_1_Windows_x64.zip','w',zipfile.ZIP_DEFLATED,compresslevel=5) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    assert not set(entries).intersection(added)
    for n in entries:
        data=z.read(n)
        assert sha(data)==prior['files'][n]
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
    for n,data in added.items(): out.writestr(n,data)
