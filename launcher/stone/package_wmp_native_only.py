"""Clean only managed obsolete editor files from the exact published WMP-1 archive."""
import hashlib
import json
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

def sha(data):
    return hashlib.sha256(data).hexdigest()

old = json.loads(Path("previous.json").read_text(encoding="utf-8-sig"))
assert old["version"] == "WMP-1" and old["channel"] == "PUBLICZNY"
assert sha(Path("previous.zip").read_bytes()) == old["full_sha256"]
legacy = {
    "START_EDYTOR.cmd",
    "Edytor/Panel.ps1",
    "Edytor/Instrukcja.txt",
    "Edytor/Klasy.json",
    "Edytor/Mods/Slowianie/mod.json",
    "Edytor/source/wmp.go",
    "Edytor/Wmp.exe",
}
with ZipFile("previous.zip") as z:
    names = [i.filename for i in z.infolist() if not i.is_dir()]
    assert len(names) == len(set(names))
    files = {n: z.read(n) for n in names}
    assert {n:sha(b) for n,b in files.items()} == old["files"]
    assert "Edytor/WMP-KOMPAT.md" in files
    removed = sorted(set(files) & legacy)
    assert "START_EDYTOR.cmd" in removed and "Edytor/Panel.ps1" in removed
    for name in removed:
        del files[name]
    # Do not silently drop unrecognized editor files or custom maps.
    assert not (set(files) & legacy)
    files["Edytor/WMP-KOMPAT.md"] += "\n## Uruchamianie edytora w wersji publicznej\n\nUruchom aktualny launcher OpenTzara (0.11 lub nowszy) i wybierz GRAJ → Edytor map. Nie uruchamiaj starego panelu ani plików CMD. Edytor kampanii pozostaje osobną funkcją.\n".encode("utf-8")
    with ZipFile("OpenTzar_WMP_1_1_Windows_x64.zip", "w", ZIP_DEFLATED) as out:
        for name, data in sorted(files.items()):
            out.writestr(name, data)

with ZipFile("OpenTzar_WMP_1_1_Windows_x64.zip") as z:
    actual = {i.filename:sha(z.read(i)) for i in z.infolist() if not i.is_dir()}
expected = {k:v for k,v in old["files"].items() if k not in removed}
expected["Edytor/WMP-KOMPAT.md"] = sha(files["Edytor/WMP-KOMPAT.md"])
assert actual == expected
assert actual["OpenTzar.exe"] == old["files"]["OpenTzar.exe"]
Path("removed-editor-files.json").write_text(json.dumps(removed, indent=2), encoding="utf-8")
print("Removed only managed obsolete editor files:", removed)
print("Engine and every remaining file except the editor instructions are byte-identical.")
