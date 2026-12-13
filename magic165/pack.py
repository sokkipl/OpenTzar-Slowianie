"""Preserve all published WMP-1.6.4 game data including the 14 new unit sets."""
from pathlib import Path
import json,zipfile,hashlib
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert prior["channel"]=="PUBLICZNY" and prior["version"]=="WMP-1.6.4"
assert sha(Path("previous.zip").read_bytes())==prior["full_sha256"]=="eb1e4a773a7ffb0e80b095b883c0be9ede413b857baccbe5f445e360ea92a68e"
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'OT_FPS_DIAG',b'ot_formation_drill'))
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile('OpenTzar_WMP_1_6_5_Windows_x64.zip','w',zipfile.ZIP_DEFLATED) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    assert "OpenTzar.exe" in entries
    for n in entries:
        data=z.read(n)
        assert sha(data)==prior['files'][n]
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
