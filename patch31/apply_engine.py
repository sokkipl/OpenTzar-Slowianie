from pathlib import Path
import hashlib,json,subprocess
root=Path.cwd();base=root/'build-editor/src';p=root/'patch31'
sha=lambda b:hashlib.sha256(b).hexdigest()
manifest=json.loads((p/'portal-handoff.json').read_text())
for e in manifest:
 f=base/e['path'];d=f.read_bytes().replace(b'\r\n',b'\n');assert sha(d)==e['before'],e['path'];f.write_bytes(d)
subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn','-'],input=(p/'portal-handoff.patch').read_bytes().replace(b'\r\n',b'\n'),check=True)
for e in manifest:
 f=base/e['path'];assert sha(f.read_bytes().replace(b'\r\n',b'\n'))==e['after'],e['path']
print('RC2.3 exact handoff patch, no other engine source changes')
