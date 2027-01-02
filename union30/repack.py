from pathlib import Path
import json,hashlib,zipfile,sys,shutil
sha=lambda b:hashlib.sha256(b).hexdigest()
mode=sys.argv[1]
if mode=='extract':
 z=zipfile.ZipFile('reviewed.zip')
 assert sha(Path('reviewed.zip').read_bytes())=='d637055ea4c92a9f10c9f69db0a08df5df3b283139ecfa839327475375ee5080' and z.testzip() is None
 a=json.loads(z.read('Candidate.payload.json'));b=json.loads(z.read('client-review-files.json'))
 assert a['files']==b['files'] and len(a['files'])==1292 and a['payloadId']=='d9c4b7f18f7241af11d986a2deda9cc96e25441eef69673f5a3f0407ee7bd6be' and a['files']['Game/OpenTzar.exe']=='67d1754269a6786d586d6f44335d6fc5717a186093d24ac2daa64a40625c945e'
 assert all(Path(n).name.lower() not in ('server.exe','verify13.exe') for n in a['files'])
 assert sha(z.read('Candidate.msi'))=='024aea68998579359502a62386d64a344b34d626f520b77dc35d1b6c74463864'
 assert b'480 passed; 0 failed' in z.read('build-editor/src/rc2-engine-tests.log')
 Path('Old.msi').write_bytes(z.read('Candidate.msi'));Path('base-beta.json').write_bytes(z.read('Candidate.payload.json'))
 for n in z.namelist():
  if n.startswith('portal-screens/') or n=='build-editor/src/rc2-engine-tests.log':
   p=Path(n);p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(z.read(n))
elif mode=='copy':
 a=json.loads(Path('base-beta.json').read_text(encoding='utf-8-sig'))['files'];src=Path(sys.argv[2])
 assert {p.relative_to(src).as_posix():sha(p.read_bytes()) for p in src.rglob('*') if p.is_file()}==a
 assert not Path('package').exists()
 shutil.copytree(src,'package')
elif mode=='verify':
 a=json.loads(Path('base-beta.json').read_text(encoding='utf-8-sig'))['files'];src=Path('package')
 now={p.relative_to(src).as_posix():sha(p.read_bytes()) for p in src.rglob('*') if p.is_file()}
 assert set(now)==set(a) and [k for k in a if a[k]!=now[k]]==['OpenTzar-FINAL-RC2.exe']
 Path('client-review-files.json').write_text(json.dumps({'files':now},indent=2),encoding='utf-8')
 author=Path('msi-ref/multi_beta_msi/msi_author.py');s=author.read_text(encoding='utf-8');old='if not fixture and "OpenTzar-FINAL-RC1.exe" not in files:'
 assert s.count(old)==1;author.write_text(s.replace(old,'if not fixture and "OpenTzar-FINAL-RC2.exe" not in files:'),encoding='utf-8')
 print('All 1291 non-launcher payload files byte-identical to public 0.29, including RC2.3 engine and UI; one managed route executable changed.')
else:raise ValueError(mode)
