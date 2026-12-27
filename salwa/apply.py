from pathlib import Path
import sys,subprocess
mode=sys.argv[1]
assert mode in ('game','launcher')
root=Path('wrota' if mode=='launcher' else 'build-editor/src')
patch=(Path(__file__).parent/(mode+'.patch')).read_bytes().replace(b'\r\n',b'\n')
files=[]
for line in patch.splitlines():
    if line.startswith(b'+++ b/'):
        f=line[6:].decode()
        assert '..' not in f and (f=='Launcher.cs' if mode=='launcher' else f.startswith('src/') and f.endswith('.rs'))
        p=root/f
        files.append(p)
        p.write_text(p.read_text(encoding='utf-8-sig'),encoding='utf8',newline='\n')
for args in (['--check'],[]):
    subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--whitespace=nowarn',*args,'-'],input=patch,cwd=root,check=True)
dest=root/'src/gameplay/rockets.rs'
assert not dest.exists()
dest.write_bytes(Path('salwa/rockets.rs').read_bytes())
print('Applied rocket salvos')
