from pathlib import Path
import io,hashlib,zipfile,sys,json
root=Path(sys.argv[1])
here=Path(__file__).parent
for part,sha in [('art','682aa7cfda93ae18909416f880dd09e09ad5e181f612b6dbd04e885b450cc07e'),('src','7b5b5d672410c846518c75fe6b29810a1d50f772f0f9d1ec54771544d511ee7d')]:
 data=b''.join(p.read_bytes() for p in sorted(here.glob(part+'.z[0-9][0-9]')))
 assert hashlib.sha256(data).hexdigest()==sha
 with zipfile.ZipFile(io.BytesIO(data)) as z:
  assert not z.testzip()
  for k in z.namelist():
   assert not any(v in k for v in ('..',':','\\')) and not k.startswith('/')
   assert k.startswith(('art/','src/','languages/')) or k in ('Cargo.toml','Cargo.lock','build.rs')
  z.extractall(root)
for name,expected in json.loads((here/'assets.json').read_text()).items():
 assert hashlib.sha256((root/name).read_bytes()).hexdigest()==expected,name
print('Slavs 1.0 sources and artwork validated')
(root/'src/frontend/regression_tests.rs').write_bytes((here/'regression_tests.rs').read_bytes())
for path in ('src/hud.rs','src/gameplay/production_tests.rs'):
 (root/path).write_bytes((here/Path(path).name).read_bytes())

# Apply outside the runner's parent checkout. Check every modified source.
import tempfile,subprocess,shutil
expected={
  "src/font.rs": "1161a57e088b4ba98552bf4aedd1802d0473affe5337bacf703c4433821acd5e",
  "src/sprite.rs": "87d09b89225c2b209d1cd2226e15d1842fc902371d3e9e58975d06bf6dbaecfe",
  "src/hud.rs": "918b2b08d824e957e57155e08fec337a0c9e2229a1847533e876b48ca4147c9d",
  "src/world.rs": "b7a327bfc91cd62476f1d1c4aaa9a2845b6e0cb0dbc2a5d865131300ea4481c1",
  "src/lib.rs": "7c0ca274be1682ea5992d4c4658a1a29896ae370268775f0265f9d34b969fa88",
  "src/slavic_art.rs": "0d483bed8b7c7018e95d80ee1fdfe8cd7855202d9102307e31d9ab219eb8310a",
  "src/menu.rs": "af743bf4d71290b14272509b57aa372b296d5408be4ac453dd42650b62fe0282",
  "src/selection.rs": "bd35a895ef3ad52a20ec082fe44108df9f548aa340f6dbabbfb158d05dd57a44",
  "src/infantry.rs": "f46bf2be1e211c74ed169291f771ebdd96488d63e703151d1c917e73381ef249",
  "src/bitmap.rs": "81ab08ca6de78a5ef52cf05251c0fcef36ded5ce6a5f43caf4485807445047a0",
  "src/gameplay.rs": "3d4eb9dab4794e7e0b6877a3a668dd17e95e5c1fa5a9435ddc3ff8727181f155",
  "src/frontend/input.rs": "349793456a47b5665fc880df0f4a71514f78b15f25685a153aa8023b56c51b41",
  "src/frontend/tests.rs": "001484889d757cb9102e2c6327f37a1ac5bfdfe392ae521a70ac59e361804d3d",
  "src/frontend/mission.rs": "5d5010ff24cc07bb17d73c85890addd77c8fa05de84f5a05746f84597a85278d",
  "src/frontend/scene.rs": "0d8c751a3116b49588da825d2079044dfc5ad2a6346d45ef25fd23b2d4cce0df",
  "src/frontend/gameplay_tests.rs": "8c96e9e65c3b2ac4d5d6b6b873437b7abced842c64af96b227ba367e06cdbf34",
  "src/frontend/gameplay.rs": "687d436fc8df18004282adf182a201614714f3cc0c373d98d7eeb8b539dea27c",
  "src/gameplay/production_tests.rs": "a438d856d6f432c18be16713ccb51bcd719343f6f9b4881a0284e2d9950e69b6",
  "src/gameplay/formation_drill_tests.rs": "a43d8f881dc105e74f1282cf14f4fb76c95def8e1270fa53a98fb2f12c5012bd"
}
with tempfile.TemporaryDirectory() as work:
 dest=Path(work)
 for name in expected:
  (dest/name).parent.mkdir(exist_ok=True,parents=True)
  if (root/name).is_file():
   (dest/name).write_bytes((root/name).read_bytes().replace(b'\r\n',b'\n'))
 patch=(here/'game172.patch').read_bytes().replace(b'\r\n',b'\n')
 subprocess.run(['git','-c','core.autocrlf=false','apply','--whitespace=nowarn','-'],cwd=dest,input=patch,check=True)
 for name,digest in expected.items():
  data=(dest/name).read_bytes()
  assert hashlib.sha256(data).hexdigest()==digest,name
  (root/name).write_bytes(data)
print('WMP-1.7.2 game patch verified')

# Apply 1.7.3 only to a validated 1.7.2 assembly, outside the parent Git tree.
expected173 = json.loads((here / "game173.json").read_text())
with tempfile.TemporaryDirectory() as work:
 dest = Path(work)
 for name in expected173:
  assert name.startswith("src/") and ".." not in name
  (dest/name).parent.mkdir(exist_ok=True,parents=True)
  (dest/name).write_bytes((root/name).read_bytes().replace(b"\r\n",b"\n"))
 patch = (here / "game173.patch").read_bytes().replace(b"\r\n",b"\n")
 subprocess.run(["git","-c","core.autocrlf=false","apply","--whitespace=error","-"],cwd=dest,input=patch,check=True)
 for name,digest in expected173.items():
  assert hashlib.sha256((dest/name).read_bytes()).hexdigest()==digest,name
 for name in expected173:
  (root/name).write_bytes((dest/name).read_bytes())
print(f"WMP-1.7.3 verified {len(expected173)} sources")

# WMP-1.7.4 follows the verified 1.7.3 layer.
subprocess.run([sys.executable, str(here / "review174.py"), str(root)], check=True)
atlas = (here / "portraits174.png").read_bytes()
assert hashlib.sha256(atlas).hexdigest() == "c66ee990e12e9354cded23860a59a8d0e64e9829f87aa0d40145971e2661f5d1"
(root / "src/portraits174.png").write_bytes(atlas)

# V13 applies only to the validated 1.7.5 engine. Verify both Rust files
# before moving them to the assembled source tree.
world = "src/world.rs"
light = "src/world/slavic_light.rs"
with tempfile.TemporaryDirectory() as work:
    dest = Path(work)
    prior = (root/world).read_bytes().replace(b"\r\n", b"\n")
    patch = (here/"units176.patch").read_bytes().replace(b"\r\n", b"\n")
    if hashlib.sha256(prior).hexdigest() != "ce1d66d96425f90f5a5dba856c279592846975525c684862de6448b2f3fcd111":
        raise SystemExit("Expected 1.7.5 world.rs")
    if hashlib.sha256(patch).hexdigest() != "e7aa9af1fefa7a44a0c979a62921cc14ac22aa979f8d4b8126a522c39f830e90":
        raise SystemExit("Unexpected V13 overlay")
    (dest/light).parent.mkdir(parents=True)
    (dest/world).write_bytes(prior)
    subprocess.run(["git", "-c", "core.autocrlf=false", "apply", "--whitespace=error", "-"],
                   cwd=dest, input=patch, check=True)
    for name, digest in [(world, "ecdf3b5fd5aa6a5e5e2883aed5f38b4ed2d25a76ddd292808f4a26a7ed4e04f1"), (light, "dd0acb5c1cac6518610c9c4200e2cd3cb8d5c5c5cfdffb74458077b9fb476f63")]:
        if hashlib.sha256((dest/name).read_bytes()).hexdigest() != digest:
            raise SystemExit(f"V13 verification failed for {name}")
    for name in (world, light):
        (root/name).write_bytes((dest/name).read_bytes())
print("WMP-1.7.6 portraits and unit detail verified")
