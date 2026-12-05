import hashlib, json, pathlib, sys, zipfile
base,manifest,exe,out=map(pathlib.Path,sys.argv[1:]); sha=lambda b:hashlib.sha256(b).hexdigest()
old=json.loads(manifest.read_text(encoding="utf-8-sig"))
assert old["version"]=="WMP-1.1" and old["channel"]=="PUBLICZNY"
assert sha(base.read_bytes())==old["full_sha256"]=="191f739bb184262732d2bcf044eab54fd11ecf83ecc9db509965dd407078fbe7"
marker="opentzar-pathfinding-v1.txt"
with zipfile.ZipFile(base) as archive, zipfile.ZipFile(out,"w",compression=zipfile.ZIP_DEFLATED,compresslevel=5) as target:
    entries=[i.filename for i in archive.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(old["files"]) and marker not in entries
    for name in entries:
        data=archive.read(name)
        assert sha(data)==old["files"][name], name
        target.writestr(name,exe.read_bytes() if name=="OpenTzar.exe" else data)
    target.writestr(marker,b"OPEN_TZAR_PATHFINDING_V1\n")
with zipfile.ZipFile(out) as target:
    assert target.testzip() is None
    changed={k for k in old["files"] if sha(target.read(k))!=old["files"][k]}
    assert changed=={"OpenTzar.exe"}
    assert target.read(marker)==b"OPEN_TZAR_PATHFINDING_V1\n"
