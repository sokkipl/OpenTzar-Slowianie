from pathlib import Path
import json,zipfile,hashlib
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert prior["channel"]=="PUBLICZNY" and prior["version"]=="WMP-1.7.6"
assert sha(Path("previous.zip").read_bytes())==prior["full_sha256"]=="2d7542a1398096c89614b8ae6d57830582a881a72332788723a2a113d01993cf"
root=Path("build-editor/src")
exe=(root/'target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_MAGIC_GATEWAYS',b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'OT_FPS_DIAG',b'ot_formation_drill',b'--ot-check-assets'))
replace={'OpenTzar.exe':exe}
replace['opentzar-myth-gates-v1.txt']=b'Mitologiczne Wrota v1'
for p in Path("Mods/MagiczneWrota").rglob("*"):
 if not p.is_file():continue
 assert p.suffix.lower() in [".json",".png",".rle",".wav"],p
 replace[p.as_posix()]=p.read_bytes()
replace["Mitologiczne_Wrota.txt"]=(Path(__file__).parent/"Wrota.txt").read_bytes()
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile('OpenTzar_WMP_1_7_7_Windows_x64.zip','w',zipfile.ZIP_DEFLATED) as out:
 entries=[i.filename for i in z.infolist() if not i.is_dir()]
 assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
 assert "OpenTzar.exe" in entries
 for n in entries:
  data=z.read(n)
  assert sha(data)==prior['files'][n]
  out.writestr(n,replace.pop(n,data))
 for n,b in sorted(replace.items()):out.writestr(n,b)
