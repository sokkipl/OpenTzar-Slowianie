from pathlib import Path
import hashlib,json,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
assert prior['channel']=='PUBLICZNY' and prior['version']=='WMP-1.7.14'
assert sha(Path('previous.zip').read_bytes())==prior['full_sha256']=='e217e3eb14b3bae4318da26d49fdceef7ee55ba216e5e0daaf4c0d7762dec7ac'
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and int.from_bytes(exe[int.from_bytes(exe[60:64],'little')+4:][:2],'little')==0x8664
assert b'OT_NEW_MODES' in exe
name='OpenTzar_WMP_1_7_15_Windows_x64.zip'
marker='opentzar-new-modes-v1.txt'
with zipfile.ZipFile('previous.zip') as z,zipfile.ZipFile(name,'w',8) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    for n in entries:
        data=z.read(n);assert sha(data)==prior['files'][n],n
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
    out.writestr(marker,b'OT_NEW_MODES=1\n')
    out.writestr('Zmiany_1715.txt',Path('modes/Changes.txt').read_text(encoding='utf8').encode('utf-8-sig'))
with zipfile.ZipFile(name) as z:
    assert z.testzip() is None
    assert {n for n in prior['files'] if sha(z.read(n))!=prior['files'][n]}=={'OpenTzar.exe'}
    assert z.read('OpenTzar.exe')==exe and marker in z.namelist()
