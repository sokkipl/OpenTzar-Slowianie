from pathlib import Path
import hashlib,json,subprocess,sys,shutil
here=Path(__file__).parent
kind=sys.argv[1]
assert kind in ('engine','server')
records=json.loads((here/f'{kind}.json').read_text())
digest=lambda b:hashlib.sha256(b).hexdigest()
raw=(here/f'{kind}.patch').read_bytes().replace(b'\r\n',b'\n')
assert {r['path'] for r in records}=={l[6:].decode() for l in raw.splitlines() if l.startswith(b'+++ b/')}
for r in records:
 p=Path(r['path'])
 assert not p.is_absolute() and '..' not in p.parts
 data=p.read_bytes().replace(b'\r\n',b'\n')
 assert digest(data)==r['before'],p
 p.write_bytes(data)
for opt in (['--check'],[]):
 subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--whitespace=nowarn',*opt,'-'],input=raw,check=True)
for r in records:
 assert digest(Path(r['path']).read_bytes())==r['after'],r['path']
if kind=='server':
 for name in ('ready42_test.go','postmatch42.go','postmatch42_test.go'):
  dst=Path('Online03')/name;assert not dst.exists(),dst;shutil.copyfile(here/name,dst)
print('RC1 P1 overlay verified:',kind,len(records))
