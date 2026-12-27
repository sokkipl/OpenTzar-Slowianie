from pathlib import Path
import hashlib, subprocess
root=Path("build-editor/src")
src=Path(__file__).parent
patch=(src/"game.patch").read_bytes().replace(b"\r\n",b"\n")
for line in patch.splitlines():
    if line.startswith(b'+++ b/'):
        f=line[6:].decode()
        assert '..' not in f and f.startswith('src/') and f.endswith('.rs')
        p=root/f
        if p.exists():
            p.write_bytes(p.read_bytes().replace(b'\r\n',b'\n'))
art=(src/"report.png").read_bytes()
assert hashlib.sha256(art).hexdigest()=="0149d29cad23cb7088c25d8c9992c58f72002b23cf384264b9aa49eda8979c1d"
for flags in (['--check'],[]):
    subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn',*flags,'-'],input=patch,check=True)
(root/'src/menu/report.png').write_bytes(art)
