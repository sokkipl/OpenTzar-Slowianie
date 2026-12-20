"""WMP-1.7.4 source overlay on the validated 1.7.3 release."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent

def read(path):
    return path.read_bytes().replace(b"\r\n", b"\n")

def digest(data):
    return hashlib.sha256(data).hexdigest()

def apply(root, layer="review174"):
    manifest = json.loads((HERE / f"{layer}.json").read_text(encoding="utf-8"))
    patch = read(HERE / f"{layer}.patch")
    if digest(patch) != manifest["patch"]:
        raise SystemExit("Incorrect review patch checksum")
    files = manifest["sources"]
    inputs = {}
    for name in files:
        p = root / name
        if not (name.startswith("src/") and p.suffix == ".rs"
                and p.resolve().is_relative_to((root / "src").resolve())
                and p.is_file() and not p.is_symlink() and ".." not in name):
            raise SystemExit(f"Invalid source path: {name}")
        inputs[name] = read(p)
    if all(digest(inputs[n]) == hashes[1] for n, hashes in files.items()):
        print("Review already installed and verified")
        return
    with tempfile.TemporaryDirectory() as work:
        dest = Path(work)
        for n, hashes in files.items():
            if digest(inputs[n]) != hashes[0]:
                raise SystemExit(f"Expected clean input for {layer}: {n}")
            (dest/n).parent.mkdir(exist_ok=True, parents=True)
            (dest/n).write_bytes(inputs[n])
        subprocess.run(["git", "-c", "core.autocrlf=false", "apply",
                        "--whitespace=error", "-"], cwd=dest, input=patch, check=True)
        for n, hashes in files.items():
            if digest(read(dest/n)) != hashes[1] or read(root/n) != inputs[n]:
                raise SystemExit(f"Source verification failed: {n}")
        for n in files:
            (root/n).write_bytes(read(dest/n))
    print(f"{layer} verified {len(files)} updated sources")

if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python slavs10/review174.py build-editor/src")
    root = Path(sys.argv[1]).resolve()
    final = json.loads((HERE / "candidate175.json").read_text(encoding="utf-8"))
    if not all(digest(read(root / n)) == sig[1] for n, sig in final["sources"].items()):
        apply(root)
    apply(root, "candidate175")
