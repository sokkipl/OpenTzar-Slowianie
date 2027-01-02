from pathlib import Path
import hashlib,json,subprocess
root=Path.cwd();base=root/'build-editor/src';p=root/'patch31next'
sha=lambda b:hashlib.sha256(b).hexdigest()
manifest=json.loads((p/'offline-skirmish.json').read_text())
for e in manifest:
 f=base/e['path']
 if e['before'] is None:assert not f.exists(),e['path'];continue
 d=f.read_bytes().replace(b'\r\n',b'\n');assert sha(d)==e['before'],e['path'];f.write_bytes(d)
subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn','-'],input=(p/'offline-skirmish.patch').read_bytes().replace(b'\r\n',b'\n'),check=True)
for e in manifest:
 f=base/e['path'];assert sha(f.read_bytes().replace(b'\r\n',b'\n'))==e['after'],e['path']
print('RC2.3 + handoff + offline-skirmish exact source verified')
