from pathlib import Path
import hashlib,zipfile,re,json
root=Path("build-editor/src")
assert (root/"Cargo.toml").is_file()
manifest=json.loads(Path("fleet25/manifest.json").read_text())
for name,digest,pattern in [
    ("source.zip","7177c48a8258cfbbf0c9a70f5d666cb4d72e12145ee5142cfa22e3966a24a121",r"src/(?:\w+/)*\w+\.rs"),
    ("art.zip","04c92b5934490334170787802a7d3cc0bb71ae9675d894f5fd98754ff25f646c",r"art/fleet/\w+\.(?:png|ini|rle|txt)"),
]:
    path=Path("fleet25")/name
    assert hashlib.sha256(path.read_bytes()).hexdigest()==digest
    with zipfile.ZipFile(path) as a:
        assert len(a.namelist())==len(set(a.namelist()))
        if name=='source.zip': assert set(a.namelist())==set(manifest)
        for p in a.namelist():
            assert re.fullmatch(pattern,p),p
            out=root/p
            assert out.resolve().is_relative_to(root.resolve())
            if manifest.get(p) is None: assert not out.exists(),p
            else: assert hashlib.sha256(out.read_bytes()).hexdigest()==manifest[p],p
            out.parent.mkdir(parents=True,exist_ok=True)
            out.write_bytes(a.read(p))
