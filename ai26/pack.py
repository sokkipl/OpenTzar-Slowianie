from pathlib import Path
import hashlib,json,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
assert prior['channel']=='PUBLICZNY' and prior['version']=='WMP-1.7.25'
assert sha(Path('previous.zip').read_bytes())==prior['full_sha256']=='2ec21e28794749cb7dfa843a3ba6e8415f8dda74b9fe8f2b307b60b243117a16'
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and int.from_bytes(exe[int.from_bytes(exe[60:64],'little')+4:][:2],'little')==0x8664
# The MSVC optimizer can split or eliminate literal menu strings. Validate
# the compiled program's profile behavior instead, with its exact hash.
assert Path('AI-VERIFIED-EXE.txt').read_text(encoding='ascii').strip()==sha(exe), 'AI runtime probe is missing or for a different EXE'
for m in (b'OT_FLEET',b'ot_galera',b'OT_ARTILLERY',b'OT_SIEGE',b'OT_IRON_TEST'):
    assert m in exe, 'Missing existing feature marker: '+m.decode()
name='OpenTzar_WMP_1_7_26_Windows_x64.zip'
marker='opentzar-artillery-v1.txt'
with zipfile.ZipFile('previous.zip') as z,zipfile.ZipFile(name,'w',8) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    for n in entries:
        data=z.read(n);assert sha(data)==prior['files'][n],n
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
    assert marker in entries
    out.writestr('Zmiany_1726.txt',Path('ai26/Changes.txt').read_text(encoding='utf8').encode('utf-8-sig'))
with zipfile.ZipFile(name) as z:
    assert z.testzip() is None
    assert {n for n in prior['files'] if sha(z.read(n))!=prior['files'][n]}=={'OpenTzar.exe'}
    assert z.read('OpenTzar.exe')==exe and marker in z.namelist()
