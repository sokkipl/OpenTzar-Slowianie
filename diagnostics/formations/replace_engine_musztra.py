"""Replace only the executable and add the capability file on exact WMP-1.2."""
import hashlib, json, pathlib, sys, zipfile

base, manifest, exe, out = map(pathlib.Path, sys.argv[1:])
sha = lambda b: hashlib.sha256(b).hexdigest()
old = json.loads(manifest.read_text(encoding="utf-8-sig"))
assert old["version"] == "WMP-1.2" and old["channel"] == "PUBLICZNY"
assert sha(base.read_bytes()) == old["full_sha256"] == "648057f34a9dc9f135c9d43b53635cf8f9c866abdee287d79fa7195e0715b4fc"
marker = "opentzar-formations-v1.txt"
data = exe.read_bytes()
assert data.startswith(b"MZ") and all(s in data for s in (b"ot_formation_drill",b"ot_formation_combined",b"OT_FORMATIONS",b"OT_PF_MOD"))
with zipfile.ZipFile(base) as archive, zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=5) as target:
    entries = [i.filename for i in archive.infolist() if not i.is_dir()]
    assert len(entries) == len(set(entries)) and set(entries) == set(old["files"]) and marker not in entries
    assert "opentzar-pathfinding-v1.txt" in entries
    for name in entries:
        previous = archive.read(name)
        assert sha(previous) == old["files"][name], name
        target.writestr(name, data if name == "OpenTzar.exe" else previous)
    target.writestr(marker,b"OPEN_TZAR_FORMATIONS_V1\n")
with zipfile.ZipFile(out) as target:
    assert target.testzip() is None
    changed = {k for k in old["files"] if sha(target.read(k)) != old["files"][k]}
    assert changed == {"OpenTzar.exe"}
    assert target.read(marker) == b"OPEN_TZAR_FORMATIONS_V1\n"
