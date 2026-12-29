from pathlib import Path
import hashlib, json, subprocess
root=Path('build-editor/src'); stage=Path(__file__).resolve().parent
manifest=json.loads((stage/'manifest.json').read_text()); assert (root/'Cargo.toml').is_file()
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
for n,v in manifest['files'].items():
 p=root/n
 assert p.resolve().is_relative_to(root.resolve()) and n.startswith('src/') and n.endswith('.rs')
 if v['before'] is None: assert not p.exists(),n
 else:
  assert p.is_file(),n
  if sha(p)!=v['before']:
   data=p.read_bytes().replace(b'\r\n',b'\n')
   assert hashlib.sha256(data).hexdigest()==v['before'],n
   p.write_bytes(data)
  assert sha(p)==v['before'],n
patch=(stage/'game.patch').read_bytes().replace(b'\r\n',b'\n')
for args in (['--check'],[]):
 subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn',*args,'-'],input=patch,check=True)
for n,v in manifest['files'].items(): assert sha(root/n)==v['after'],n
print('Exact PERF TEST01 sources verified')
