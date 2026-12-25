from pathlib import Path
import hashlib,json,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
assert prior['channel']=='PUBLICZNY' and prior['version']=='WMP-1.7.12'
assert sha(Path('previous.zip').read_bytes())==prior['full_sha256']=='93bbd16752857d5d60031963e722043df5d624cff8a6ca0fe0a34f9ef5969389'
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_MAGIC_GATEWAYS',b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'OT_FPS_DIAG',b'ot_formation_drill',b'--ot-check-assets'))
assert int.from_bytes(exe[int.from_bytes(exe[60:64],'little')+4:][:2],'little')==0x8664
output='OpenTzar_WMP_1_7_13_Windows_x64.zip'
checklist=Path('wmp1713/Testy.txt').read_text(encoding='utf-8').encode('utf-8-sig')
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile(output,'w',zipfile.ZIP_DEFLATED) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    for n in entries:
        data=z.read(n)
        assert sha(data)==prior['files'][n],n
        out.writestr(n,exe if n=='OpenTzar.exe' else data)
    out.writestr('Testy_1713.txt',checklist)
with zipfile.ZipFile(output) as z:
    assert z.testzip() is None
    assert {n for n in prior['files'] if sha(z.read(n))!=prior['files'][n]}=={'OpenTzar.exe'}
    assert z.read('OpenTzar.exe')==exe and z.read('Testy_1713.txt')==checklist
    print('Only executable replaced, checklist added; all 1.7.12 resources unchanged.')
