from pathlib import Path, PurePosixPath
import hashlib,io,json,tarfile,zipfile,wave
sha=lambda b:hashlib.sha256(b).hexdigest()
root=Path(__file__).parent
p=Path('previous.zip')
prior=json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
assert prior['channel']=='PUBLICZNY' and prior['version']=='WMP-1.7.8'
assert sha(p.read_bytes())==prior['full_sha256']=='88a454ef290bd1cbaf0f4e286021ec2fe90779eacfb693a4cf5967beb154bae1'
blob=b''.join(f.read_bytes() for f in sorted(root.glob('payload.xz.??')))
assert sha(blob)=='15eb55d8e8cec55857732c1a3eddf4c911d4727c5fc71716c1dcd79481da8d62'
expected=json.loads((root/'payload.json').read_text())
repl={}
with tarfile.open(fileobj=io.BytesIO(blob),mode='r:xz') as tar:
    for i in tar:
        n=i.name
        assert i.isfile() and n in expected and n not in repl and n in prior['files'],n
        b=tar.extractfile(i).read(); assert sha(b)==expected[n]
        if n.startswith('Mods/MagiczneWrota/dzwieki/') and n.endswith('.wav'):
            with wave.open(io.BytesIO(b),'rb') as w:assert (w.getnchannels(),w.getsampwidth(),w.getframerate())==(1,2,22050) and w.getnframes()>0
        else:
            assert n.startswith('Mods/MagiczneWrota/rozkazy/mw_') and n.endswith('.png') and b[:8]==b'\x89PNG\r\n\x1a\n',n
        repl[n]=b
assert set(repl)==set(expected)
assert sum(n.endswith('.wav') for n in repl)==288 and sum(n.endswith('.png') for n in repl)==36
exe=Path('build-editor/src/target/release/retzar.exe').read_bytes()
assert exe.startswith(b'MZ') and all(x in exe for x in (b'OT_MAGIC_GATEWAYS',b'OT_RENDERER',b'OT_PF_MOD',b'OT_FORMATIONS',b'OTINV1',b'otinventory',b'OT_FPS_DIAG',b'ot_formation_drill',b'--ot-check-assets'))
repl['OpenTzar.exe']=exe
output='OpenTzar_WMP_1_7_9_Windows_x64.zip'
with zipfile.ZipFile(p) as z, zipfile.ZipFile(output,'w',zipfile.ZIP_DEFLATED) as out:
    entries=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
    for n in entries:
        b=z.read(n);assert sha(b)==prior['files'][n],n
        if n=='Mitologiczne_Wrota.txt':
            b=b.replace('Wrota Smoków'.encode(),'Jadeitowe Wrota'.encode()).replace('Wrota Smoka'.encode(),'Jadeitowe Wrota'.encode())
        out.writestr(n,repl.pop(n,b))
    assert not repl
with zipfile.ZipFile(output) as out:
    assert out.testzip() is None
    changed={n for n in prior['files'] if sha(out.read(n))!=prior['files'][n]}
    assert 'OpenTzar.exe' in changed and changed <= set(expected)|{'OpenTzar.exe','Mitologiczne_Wrota.txt'}
    assert all(sha(out.read(n))==h for n,h in expected.items())
    print('Modified:',len(changed),'files; remaining WMP-1.7.8 content preserved')
