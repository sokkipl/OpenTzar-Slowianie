"""Private test export. Replace only the exe of the pinned, public WMP-1.6.1 ZIP."""
from pathlib import Path
import json,zipfile,hashlib
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert prior["channel"]=="PUBLICZNY" and prior["version"]=="WMP-1.6.1"
assert sha(Path("previous.zip").read_bytes())==prior["full_sha256"]=="50c6a59561bc6d394e3d3eb9b8923c5913b793e3a51d76684048645fda4bfc79"
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'OT_FPS_DIAG'))
out_path=Path('OpenTzar_Turbo_TEST02_Windows_x64.zip')
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile(out_path,'w',zipfile.ZIP_DEFLATED,compresslevel=5) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    for n in entries:
        data=z.read(n)
        assert sha(data)==prior['files'][n]
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
Path('test-hashes.json').write_text(json.dumps(dict(full_sha256=sha(out_path.read_bytes()),exe=sha(exe))))
