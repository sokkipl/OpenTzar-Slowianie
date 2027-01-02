from pathlib import Path
import json,hashlib,zipfile,sys,shutil
sha=lambda b:hashlib.sha256(b).hexdigest()
mode=sys.argv[1]
if mode=='extract':
 z=zipfile.ZipFile('reviewed.zip')
 assert sha(Path('reviewed.zip').read_bytes())=='8a20f9488e8c120e79049fae9096caddacc180973b0605a977ae68d23fd8361e' and z.testzip() is None
 a=json.loads(z.read('Candidate.payload.json'));b=json.loads(z.read('client-review-files.json'))
 assert a['files']==b['files'] and len(a['files'])==1292 and a['payloadId']=='650f95216ebceea22887df1262545c5b52c3099d5a475842b36ff1812e02f3c8' and a['files']['Game/OpenTzar.exe']=='67d1754269a6786d586d6f44335d6fc5717a186093d24ac2daa64a40625c945e'
 assert all(Path(n).name.lower() not in ('server.exe','verify13.exe') for n in a['files'])
 assert sha(z.read('Candidate.msi'))=='c7a9912d3f389062168b051e0de316da9704d4233b2423407fcd8cc1135b9d16'
 assert b'480 passed; 0 failed' in z.read('build-editor/src/rc2-engine-tests.log')
 Path('Old.msi').write_bytes(z.read('Candidate.msi'));Path('base-beta.json').write_bytes(z.read('Candidate.payload.json'))
elif mode=='copy':
 a=json.loads(Path('base-beta.json').read_text(encoding='utf-8-sig'))['files'];src=Path(sys.argv[2])
 assert {p.relative_to(src).as_posix():sha(p.read_bytes()) for p in src.rglob('*') if p.is_file()}==a
 assert not Path('package').exists()
 shutil.copytree(src,'package')
elif mode=='engine':
 src=Path('candidate-engine');d=(src/'OpenTzar.exe').read_bytes();assert sha(d)==(src/'engine.sha256').read_text(encoding='utf-8-sig').strip()
 logs=(src/'rc2-engine-tests.log').read_text(encoding='utf-8-sig')
 assert '484 passed; 0 failed' in logs and 'main_menu_multiplayer_handoff_only_for_parent_launcher ... ok' in logs
 for test in ('offline_skirmish_old_and_new_save_codec_roundtrip','offline_skirmish_results_persist_and_deduplicate','offline_skirmish_legacy_save_identity_stable'):
  assert test+' ... ok' in logs,test
 for test in ('multi_minimap_right_click_maps_visible_cell_on_both_layouts','fixed_interface_percentages_keep_original_hit_geometry','multi_fog_bolt_does_not_disclose_a_hidden_middle_or_endpoint','multi_beta_marker'):
  assert 'test result: ok.' in (src/('rc2-'+test+'.log')).read_text(encoding='utf-8-sig')
 (Path('package/Game/OpenTzar.exe')).write_bytes(d)
 p=Path('package/Game/.ot-launcher-manifest.json');m=json.loads(p.read_text(encoding='utf-8-sig'));m['files']['OpenTzar.exe']=sha(d);m['version']='WMP-1.7.29 MULTI FINAL RC2';p.write_text(json.dumps(m,ensure_ascii=False),encoding='utf-8')
 print('Integrated reviewed engine',sha(d))
elif mode=='verify':
 a=json.loads(Path('base-beta.json').read_text(encoding='utf-8-sig'))['files'];src=Path('package')
 now={p.relative_to(src).as_posix():sha(p.read_bytes()) for p in src.rglob('*') if p.is_file()}
 assert set(now)==set(a)
 changed={k for k in a if a[k]!=now[k]}
 assert {'OpenTzar-FINAL-RC2.exe','Game/OpenTzar.exe','Game/.ot-launcher-manifest.json','ui/portal.js','ui/style.css'}<=changed
 assert changed<={'OpenTzar-FINAL-RC2.exe','Game/OpenTzar.exe','Game/.ot-launcher-manifest.json','ui/portal.js','ui/style.css','ui/v6.js','ui/index.html'},changed
 Path('client-review-files.json').write_text(json.dumps({'files':now},indent=2),encoding='utf-8')
 author=Path('msi-ref/multi_beta_msi/msi_author.py');s=author.read_text(encoding='utf-8');old='if not fixture and "OpenTzar-FINAL-RC1.exe" not in files:'
 assert s.count(old)==1;author.write_text(s.replace(old,'if not fixture and "OpenTzar-FINAL-RC2.exe" not in files:'),encoding='utf-8')
 print('0.30 payload preserved except exact approved changed engine, bridge and UI:',sorted(changed))
else:raise ValueError(mode)
