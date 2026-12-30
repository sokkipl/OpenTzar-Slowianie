from pathlib import Path
import hashlib, subprocess
root=Path("build-editor/src")
src=Path(__file__).parent
patch=(src/"game.patch").read_bytes().replace(b"\r\n",b"\n")
for line in patch.splitlines():
    if line.startswith(b'+++ b/'):
        f=line[6:].decode()
        assert '..' not in f and ((f.startswith('src/') and f.endswith('.rs')) or f=='languages/pl/missions/burden_of_the_crown.txt')
        p=root/f
        if p.exists():
            p.write_bytes(p.read_bytes().replace(b'\r\n',b'\n'))
for flags in (['--check'],[]):
    subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn',*flags,'-'],input=patch,check=True)
