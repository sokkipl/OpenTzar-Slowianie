from pathlib import Path
import gzip,hashlib,json,subprocess
root=Path("build-editor/src")
here=Path(__file__).parent
records=json.loads((here/"manifest.json").read_text())
parts=sorted(here.glob("game.patch.gz.*"))
assert parts, "No patch chunks"
raw=gzip.decompress(b"".join(p.read_bytes() for p in parts))
sha=lambda b:hashlib.sha256(b).hexdigest()
for r in records:
    n=r["path"]; p=root/n
    assert ".." not in Path(n).parts and ((n.startswith("src/") and n.endswith(".rs")) or n=="languages/pl/missions/burden_of_the_crown.txt"), n
    old=p.read_bytes().replace(b"\r\n",b"\n")
    assert sha(old)==r["before"], n
    p.write_bytes(old)
expected={r["path"] for r in records}
actual={l.decode().split(" b/after/",1)[1] for l in raw.splitlines() if l.startswith(b"diff --git a/before/")}
assert actual==expected
for flags in (["--check"],[]):
    subprocess.run(["git","-c","core.autocrlf=false","apply","--no-index","-p2","--directory=build-editor/src","--whitespace=nowarn",*flags,"-"],input=raw,check=True)
for r in records:
    assert sha((root/r["path"]).read_bytes())==r["after"],r["path"]
print(f"Verified {len(records)} editor changes on public WMP-1.7.26")
# The TEST03 property-sheet module is a newly added source file, not a patch
# to an existing public version file. Verify it and install it exactly once.
properties=here/"properties03.rs"
module=root/"src/frontend/editor/properties03.rs"
data=properties.read_bytes().replace(b"\r\n",b"\n")
assert sha(data)=="39c36bd5a3c47cc5818ae96fb6aa1bd0ff561498bf7c007552a13b30e86d81ab"
assert not module.exists()
module.write_bytes(data)
print("Verified and installed new editor property-sheet source")
