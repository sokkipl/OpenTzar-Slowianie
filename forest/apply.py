from pathlib import Path
import tempfile, hashlib, subprocess
root=Path('build-editor/src')
files={
  "src/chram/menu.ini": [
    "8a642679b46508e2fd9813f02af244f18c7bdd69c494c1ae8daafb1afc520861",
    "d42f1d4a87cb338d2321fcd417e4ca7cbdbe366d2628e78ca682cd0b8224fdb6"
  ],
  "src/gameplay.rs": [
    "5cdbdcfae11b7479c1f24a24f567cc4f2f68006b52d02de6d009ee7b1a9c86e5",
    "562f35832162174119e02511100f6f6150dfcd3eb63801d1eeb58321d85135b8"
  ],
  "src/gameplay/formation_drill_tests.rs": [
    "da1ec0a9d3daf19d18f788f789c4f5357ecc7e1518912613d944d2a3584e93d1",
    "fb247ea7fc3a9eec1da046a1f58b48ebe5e03b29ec24d7b2a6b86333501c6765"
  ],
  "src/gameplay/production_tests.rs": [
    "5a05f83cd4611fcec3a2c4de5d62f76f2e8aece6756cf494600cfea2c51a1c81",
    "2b25625bb0e92272472c0efdaf2c5322072fa0dfea83c0146e7dd983e290d07f"
  ],
  "src/hud.rs": [
    "58be3b513b252031c5441ca2c5f9ba2179bebb7e98f62f636872bd66ce9e1a07",
    "5df47bfa3bce562f3ac9db47fbcf2dd5672d7d58e1e2b5ded4cbcc6dde1998ca"
  ],
  "src/world.rs": [
    "0b2c61d949711f802b1ffedd041fe61be278a5bcd2d8b2c9703b4af919518f82",
    "49c25156b909b7b57fd8f43318d8d5f6e3fbf0ccfbf59abf102b1ec8849a16f2"
  ]
}
patch=Path('forest/forest.patch').read_bytes().replace(b'\r\n',b'\n')
def sha(data): return hashlib.sha256(data).hexdigest()
with tempfile.TemporaryDirectory() as work:
    for name,(before,after) in files.items():
        dest=Path(work)/name
        dest.parent.mkdir(parents=True,exist_ok=True)
        data=(root/name).read_bytes().replace(b'\r\n',b'\n')
        assert sha(data)==before,(name,sha(data),before)
        dest.write_bytes(data)
    subprocess.run(['git','-c','core.autocrlf=false','apply','--whitespace=error','-'],cwd=work,input=patch,check=True)
    for name,(before,after) in files.items():
        data=(Path(work)/name).read_bytes()
        assert sha(data)==after,name
        (root/name).write_bytes(data)
print('Verified all six files against WMP-1.7.9 and local regression build')
