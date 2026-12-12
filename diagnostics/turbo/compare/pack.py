from pathlib import Path
import json, hashlib, zipfile
base=Path(__file__).parent
def sha(data): return hashlib.sha256(data).hexdigest()
old=Path('base.zip')
new=Path('test/OpenTzar_Turbo_TEST02_Windows_x64.zip')
assert sha(old.read_bytes())=='50c6a59561bc6d394e3d3eb9b8923c5913b793e3a51d76684048645fda4bfc79'
record=json.loads(Path('test/test-hashes.json').read_text())
assert sha(new.read_bytes())==record['full_sha256']==Path("test/DEFENDER-APPROVED-GAME.txt").read_text().strip()
def hashes(z):
    assert not z.testzip()
    assert len(set(z.namelist()))==len(z.namelist())
    return {n:sha(z.read(n)) for n in z.namelist() if not n.endswith('/')}
with zipfile.ZipFile(old) as a, zipfile.ZipFile(new) as b:
    before,after=hashes(a),hashes(b)
    assert before.keys()==after.keys()
    assert {k for k in before if before[k]!=after[k]}=={'OpenTzar.exe'}
    assert after['OpenTzar.exe']==record['exe']
    with zipfile.ZipFile('OpenTzar_Turbo_TEST02_AB_Windows_x64.zip','w',zipfile.ZIP_DEFLATED,compresslevel=5) as z:
        for i,stem,source in [(1,'PUBLICZNA',a),(2,'TEST02',b)]:
            for n in before:
                z.writestr(stem+'/'+n,source.read(n))
            cmd=(base/'start.cmd').read_text().replace('__DIR__',stem).replace('\n','\r\n')
            z.writestr(f'{i}_{stem}.cmd',cmd.encode('ascii'))
        z.writestr('3_WYNIKI.html',(base/'wyniki.html').read_bytes())
        z.writestr('0_CZYTAJ.txt',(base/'instrukcja.txt').read_text(encoding="utf-8").replace('\n','\r\n').encode('utf-8-sig'))
