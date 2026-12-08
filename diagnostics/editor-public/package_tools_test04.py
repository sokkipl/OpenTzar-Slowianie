"""Package only the editor-tools test engine on verified WMP-1.6."""
import hashlib,json,pathlib,sys,zipfile
base,manifest,exe,out=map(pathlib.Path,sys.argv[1:])
sha=lambda b:hashlib.sha256(b).hexdigest()
old=json.loads(manifest.read_text(encoding="utf-8-sig"))
assert old["version"]=="WMP-1.6" and old["channel"]=="PUBLICZNY"
assert sha(base.read_bytes())==old["full_sha256"]
data=exe.read_bytes()
assert data.startswith(b"MZ") and all(s in data for s in (b"ot_formation_drill",b"ot_formation_combined",b"OT_FORMATIONS",b"OT_PF_MOD",b"OTINV1",b"otinventory"))
starter="START_EDYTOR_TEST04.cmd"
launcher=b'@echo off\r\npushd "%~dp0" || exit /b 1\r\n"OpenTzar.exe" --editor --root .\r\nset "RUN_RESULT=%ERRORLEVEL%"\r\npopd\r\nexit /b %RUN_RESULT%\r\n'
with zipfile.ZipFile(base) as archive,zipfile.ZipFile(out,"w",compression=zipfile.ZIP_DEFLATED,compresslevel=5) as target:
    entries=[i.filename for i in archive.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(old["files"])
    assert {"OpenTzar.exe","opentzar-pathfinding-v1.txt","opentzar-formations-v1.txt","Edytor/WMP-KOMPAT.md","Edytor/RC1-ACCEPTANCE.md","Edytor/Inter-LICENSE.txt"}<=set(entries)
    for name in entries:
        previous=archive.read(name)
        assert sha(previous)==old["files"][name],name
        target.writestr(name,data if name=="OpenTzar.exe" else previous)
    assert starter not in entries
    target.writestr(starter,launcher)
with zipfile.ZipFile(out) as target:
    assert set(target.namelist())==set(old["files"])|{starter}
    assert target.read(starter)==launcher
    assert target.testzip() is None
    assert {k for k in old["files"] if sha(target.read(k))!=old["files"][k]}=={"OpenTzar.exe"}
