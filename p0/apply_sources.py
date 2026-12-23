from pathlib import Path
import hashlib,io,json,tarfile
sha=lambda x:hashlib.sha256(x).hexdigest()
root=Path('build-editor/src'); stage=Path(__file__).parent
old=json.loads((stage/'base-hashes.json').read_text()); new=json.loads((stage/'source-hashes.json').read_text()); assert set(old)==set(new)
for n,h in old.items():
    p=root/n
    if h is None: assert not p.exists(),n
    else: assert p.is_file() and sha(p.read_bytes().replace(b'\r\n',b'\n'))==h,('wrong base',n)
repl={}
with tarfile.open(stage/'sources.tar.xz','r:xz') as t:
    for i in t:
        assert i.isfile() and i.name in new and i.name not in repl
        b=t.extractfile(i).read(); assert sha(b)==new[i.name],i.name;repl[i.name]=b
assert set(repl)==set(new)
for n,b in repl.items():
    p=root/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b)
print('All previous source hashes matched. Applied the exact eight tested sources.')
