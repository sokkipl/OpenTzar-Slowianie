"""Package the merged editor engine over the exact current public game."""
import hashlib, json, pathlib, sys, zipfile
base, manifest, exe, docs, out = map(pathlib.Path, sys.argv[1:])
sha=lambda b:hashlib.sha256(b).hexdigest()
old=json.loads(manifest.read_text(encoding="utf-8-sig"))
assert old["version"]=="WMP-1.3" and old["channel"]=="PUBLICZNY"
assert sha(base.read_bytes())==old["full_sha256"]
data=exe.read_bytes()
assert data.startswith(b"MZ") and all(s in data for s in (b"ot_formation_drill",b"ot_formation_combined",b"OT_FORMATIONS",b"OT_PF_MOD",b"OTINV1",b"otinventory"))
marker="Edytor/RC1-ACCEPTANCE.md"
with zipfile.ZipFile(base) as archive, zipfile.ZipFile(out,"w",compression=zipfile.ZIP_DEFLATED,compresslevel=5) as target:
    entries=[i.filename for i in archive.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(old["files"]) and marker not in entries
    assert {"opentzar-pathfinding-v1.txt","opentzar-formations-v1.txt","Edytor/WMP-KOMPAT.md"}<=set(entries)
    for name in entries:
        previous=archive.read(name)
        assert sha(previous)==old["files"][name],name
        target.writestr(name,data if name=="OpenTzar.exe" else previous)
    target.writestr(marker,docs.read_bytes())
with zipfile.ZipFile(out) as target:
    assert target.testzip() is None
    assert {k for k in old["files"] if sha(target.read(k))!=old["files"][k]}=={"OpenTzar.exe"}
    assert target.read(marker)==docs.read_bytes()
