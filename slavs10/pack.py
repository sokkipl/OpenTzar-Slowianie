from pathlib import Path
import json,zipfile,hashlib
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert prior["channel"]=="PUBLICZNY" and prior["version"]=="WMP-1.7.3"
assert sha(Path("previous.zip").read_bytes())==prior["full_sha256"]=="f2af2c494a17eaa09227d62f9c5a4f5c47bef217c0b9e33eb3834b78e41162e8"
root=Path("build-editor/src")
exe=(root/'target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'OT_FPS_DIAG',b'ot_formation_drill',b'--ot-check-assets'))
replace={'OpenTzar.exe':exe}
for name,digest in json.loads((Path(__file__).parent/'assets.json').read_text()).items():
 data=(root/name).read_bytes()
 assert sha(data)==digest,name
 replace['src/'+name]=data
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile('OpenTzar_WMP_1_7_4_Windows_x64.zip','w',zipfile.ZIP_DEFLATED) as out:
 entries=[i.filename for i in z.infolist() if not i.is_dir()]
 assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
 assert "OpenTzar.exe" in entries
 for n in entries:
  data=z.read(n)
  assert sha(data)==prior['files'][n]
  out.writestr(n,replace.pop(n,data))
 for n,b in sorted(replace.items()):out.writestr(n,b)
