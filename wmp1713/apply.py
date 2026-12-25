from pathlib import Path
import base64, hashlib, json, zlib, tempfile, subprocess
root=Path("build-editor/src").resolve()
here=Path(__file__).parent
manifest=json.loads((here/"source-manifest.json").read_text())
raw=zlib.decompress(base64.b64decode(b''.join(p.read_bytes() for p in sorted(here.glob("patch.b64.*")))))
sha=lambda b:hashlib.sha256(b).hexdigest()
norm=lambda b:b.replace(b"\r\n",b"\n")
assert sha(raw)==manifest["payload_sha256"]
files=manifest["files"]
assert not(set(files)&set(manifest["protected"]))
for name,s in files.items():
    p=root/name
    assert p.resolve().is_relative_to(root) and (name.startswith("src/") or name=="examples/fix6_preview_qa.rs") and p.suffix==".rs"
    before=sha(norm(p.read_bytes())) if p.is_file() else None
    assert before==s["before"],(name,before,s["before"])
for name,expected in manifest["protected"].items():
    assert sha(norm((root/name).read_bytes()))==expected,name
with tempfile.TemporaryDirectory() as work:
    work=Path(work)
    for name,s in files.items():
        p=work/name;p.parent.mkdir(parents=True,exist_ok=True)
        if s["before"]:p.write_bytes(norm((root/name).read_bytes()))
    subprocess.run(["git","-c","core.autocrlf=false","apply","--whitespace=nowarn","-"],cwd=work,input=raw,check=True)
    assert {p.relative_to(work).as_posix() for p in work.rglob("*") if p.is_file()}==set(files)
    for name,s in files.items():
        data=(work/name).read_bytes();assert sha(data)==s["after"],name
        p=root/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
for name,expected in manifest["protected"].items():
    assert sha(norm((root/name).read_bytes()))==expected,name
print("Approved FIX6 applied; 1.7.12 campaign movement/pathing preserved byte-for-byte (LF normalized).")
