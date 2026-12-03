"""Package the exact WMP executable tested in run 47150369331 over the public player."""
import hashlib
import json
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

def sha(data):
    return hashlib.sha256(data).hexdigest()

previous = json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert previous["version"] == "TEST20.4-B3.2" and previous["channel"] == "PUBLICZNY"
assert sha(Path("previous.zip").read_bytes()) == previous["full_sha256"]
assert sha(Path("tested.zip").read_bytes()) == "9c54d3edccb9a3a32dce9280297941aec845a73c364f0ac262aefe4d4a6984d0"
with ZipFile("previous.zip") as old, ZipFile("tested.zip") as tested:
    files = {i.filename: old.read(i) for i in old.infolist() if not i.is_dir()}
    assert {k: sha(v) for k,v in files.items()} == previous["files"]
    names = json.loads(tested.read("editor-test-files.json").decode("utf-8-sig"))
    for key, digest in names.items():
        payload = tested.read("Test/Game/" + key)
        assert sha(payload) == digest
        if key != "OpenTzar.exe":
            assert sha(files[key]) == digest, key
    files["OpenTzar.exe"] = tested.read("Test/Game/OpenTzar.exe")
    files["Edytor/WMP-KOMPAT.md"] = tested.read("WMP-KOMPAT.md")
    with ZipFile("OpenTzar_WMP_1_Windows_x64.zip", "w", ZIP_DEFLATED) as out:
        for key, payload in sorted(files.items()):
            out.writestr(key,payload)
