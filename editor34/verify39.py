"""Apply the editor changes to the verified TEST36 RC tree."""
from pathlib import Path
import hashlib, subprocess
records = {'src/world/editor_catalog/campaign.rs': ('d0f55a635540e93ed024aad362353eac24786b56c1fd4702b9aff3b0465e7e70', '860a6db5d1832955e6ce314a0cdbb2ce4bd02f2966b80530858e09198c47d173'), 'src/scenario.rs': ('a96ad6e896e3f9e0eea338fbe507dae31e461495ff1880d02af161816d1ee807', '8a10045b13bc49169816d501ba65cbf41eebc91385e1d328b2dddb9e2f9e2aa7'), 'src/world/editor_catalog/workspace.rs': ('4aefa36ca689a3cd44efe80e4eb6dd4f4e584b9f525fb2359bd5cd888c7d38cf', '72533817f41ee1315e10e54d977ef2a33ff3cc71ac5da9e1aad53c8f673fcf4f')}
root = Path("build-editor/src")
patch = Path(__file__).with_name("test39.patch").read_bytes().replace(b"\r\n", b"\n")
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
print("Verified WCM index, mission IDs, hero transfer and native WMP descriptions")
