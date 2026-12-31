from pathlib import Path
import hashlib, json, subprocess, base64, gzip
here=Path(__file__).parent
root=Path('build-editor/src')
records=json.loads((here/'manifest.json').read_text())
raw=gzip.decompress(base64.b64decode(''.join(p.read_text().strip() for p in sorted(here.glob('patch.*.b64'))),validate=True))
sha=lambda b:hashlib.sha256(b).hexdigest()
assert {r['path'] for r in records}=={l[6:].decode() for l in raw.splitlines() if l.startswith(b'+++ b/')}
for r in records:
 n=r['path'];p=root/n
 assert n.startswith('src/') and n.endswith('.rs') and '..' not in Path(n).parts
 if r['before'] is None:assert not p.exists(),n
 else:
  data=p.read_bytes().replace(b'\r\n',b'\n');assert sha(data)==r['before'],n;p.write_bytes(data)
for flags in (['--check'],[]):
 subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn',*flags,'-'],input=raw,check=True)
for r in records:assert sha((root/r['path']).read_bytes())==r['after'],r['path']
print(f'Verified TEST41 online overlay, {len(records)} Rust files over exact WMP-1.7.28')
