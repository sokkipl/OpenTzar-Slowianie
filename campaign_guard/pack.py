from pathlib import Path
import zipfile,hashlib
old=Path('previous.zip')
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(old.read_bytes())=='05ad04174b719b32bb7bb95251cdbe2880b2285df5ce30ea78b04d60cc8fb74e'
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and int.from_bytes(exe[int.from_bytes(exe[60:64],'little')+4:][:2],'little')==0x8664
out=Path('OpenTzar_Kampania_SI_TEST01_Windows_x64.zip')
with zipfile.ZipFile(old) as z, zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as w:
    for n in z.namelist():
        if not n.endswith('/'):w.writestr(n,exe if n=='OpenTzar.exe' else z.read(n))
    w.writestr('TEST_KAMPANIA_SI.txt',Path('campaign_guard/Testy.txt').read_text(encoding='utf-8').encode('utf-8-sig'))
with zipfile.ZipFile(old) as z, zipfile.ZipFile(out) as w:
    assert w.testzip() is None
    assert {n for n in z.namelist() if not n.endswith('/') and z.read(n)!=w.read(n)}=={'OpenTzar.exe'}
print('TEST01 SHA256',sha(out.read_bytes()))
