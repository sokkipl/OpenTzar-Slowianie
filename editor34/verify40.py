"""Apply the editor changes to the verified TEST36 RC tree."""
from pathlib import Path
import hashlib, subprocess
records = {'src/world/editor_catalog/workspace.rs': ('72533817f41ee1315e10e54d977ef2a33ff3cc71ac5da9e1aad53c8f673fcf4f', 'd648e18d1070669bd49aa4ec2ebac9b19200e760e8e1fded055fc05045745d61')}
root = Path("build-editor/src")
patch = Path(__file__).with_name("test40.patch").read_bytes().replace(b"\r\n", b"\n")
for name, (before, _) in records.items():
    p = root / name
    data = p.read_bytes().replace(b"\r\n", b"\n")
    assert hashlib.sha256(data).hexdigest() == before, name
    p.write_bytes(data)
for flags in (["--check"], []):
    subprocess.run(["git", "-c", "core.autocrlf=false", "apply", "--no-index",
        "--directory=build-editor/src", "--whitespace=nowarn", *flags, "-"], input=patch, check=True)
for name, (_, after) in records.items():
    assert hashlib.sha256((root / name).read_bytes()).hexdigest() == after, name
print("TEST40 verified: non-mutating check for empty loss selectors")
