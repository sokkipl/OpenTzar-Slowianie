from pathlib import Path
import hashlib,json,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
assert prior['channel']=='PUBLICZNY' and prior['version']=='WMP-1.7.13'
assert sha(Path('previous.zip').read_bytes())==prior['full_sha256']=='05ad04174b719b32bb7bb95251cdbe2880b2285df5ce30ea78b04d60cc8fb74e'
test=Path('tested/OpenTzar_Kampania_SI_TEST01_Windows_x64.zip')
assert sha(test.read_bytes())==Path('tested/DEFENDER-APPROVED-GAME.txt').read_text().strip()
with zipfile.ZipFile(test) as z:
    assert z.testzip() is None
    assert {n for n in prior['files'] if sha(z.read(n))!=prior['files'][n]}=={'OpenTzar.exe'}
    assert set(z.namelist())==set(prior['files'])|{'TEST_KAMPANIA_SI.txt'}
    exe=z.read('OpenTzar.exe')
assert exe.startswith(b'MZ') and int.from_bytes(exe[int.from_bytes(exe[60:64],'little')+4:][:2],'little')==0x8664
output='OpenTzar_WMP_1_7_14_Windows_x64.zip'
notes=Path('campaign_guard_public/Changes.txt').read_text(encoding='utf-8').encode('utf-8-sig')
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile(output,'w',zipfile.ZIP_DEFLATED) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    for n in entries:
        data=z.read(n);assert sha(data)==prior['files'][n],n
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
    out.writestr('Zmiany_1714.txt',notes)
with zipfile.ZipFile(output) as z:
    assert z.testzip() is None
    assert {n for n in prior['files'] if sha(z.read(n))!=prior['files'][n]}=={'OpenTzar.exe'}
    assert z.read('OpenTzar.exe')==exe and z.read('Zmiany_1714.txt')==notes
print('Approved TEST01 executable used unchanged; previous resources all unchanged.')
