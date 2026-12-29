from pathlib import Path
import hashlib,zipfile,re
root=Path("build-editor/src")
assert (root/"Cargo.toml").is_file()
for name,digest,pattern in [
    ("source.zip", "305759550b31a6b9adf0d07b4fb653b6f4166e87d23859ed8276911fc86ac745", r"src/(?:\w+/)*\w+\.rs"),
    ("art.zip", "5a27f2a60e3cc14195a4355cdcde4ae0e8d60647140f13ac04f53020760026a0", r"art/siege/\w+\.(?:png|ini|rle)"),
]:
    path=Path("siege23")/name
    assert hashlib.sha256(path.read_bytes()).hexdigest()==digest
    with zipfile.ZipFile(path) as a:
        for p in a.namelist():
            assert re.fullmatch(pattern,p),p
            out=root/p
            assert out.resolve().is_relative_to(root.resolve())
            out.parent.mkdir(parents=True,exist_ok=True)
            out.write_bytes(a.read(p))
