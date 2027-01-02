from pathlib import Path, PurePosixPath
import hashlib, json, zipfile, shutil, stat
base=Path('public1728.zip')
sha=lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
expected="72bfb8ae5dba06f3a5c75be329af92d072fa24f36bc4b337f8d484ec77d13b63"
assert sha(base)==expected, "Wrong public base"
root=Path('package/Game')
root.mkdir(parents=True,exist_ok=False)
names=set()
with zipfile.ZipFile(base) as z:
 for e in z.infolist():
  if e.is_dir():continue
  n=e.filename
  p=PurePosixPath(n)
  assert not p.is_absolute() and "\\" not in n and ":" not in n and all(x not in ('','.','..') for x in n.split('/')), n
  assert n.lower() not in names and not stat.S_ISLNK(e.external_attr>>16),n
  names.add(n.lower())
  d=root.joinpath(*p.parts);d.parent.mkdir(parents=True,exist_ok=True)
  with z.open(e) as f,d.open('wb') as o:shutil.copyfileobj(f,o)
assert len(names)==1277 and 'opentzar.exe' in names and '.ot-launcher-manifest.json' not in names
shutil.copyfile('build-editor/src/target/release/retzar.exe',root/'OpenTzar.exe')
# The offline game's manual batch entry point is not used by the direct multiplayer
# portal, which launches the game executable itself. Exclude only the exact known
# helper; the MSI payload validator remains unchanged and fails for unexpected files.
offline_entry=root/'START_SLOWIANIE.cmd'
assert offline_entry.is_file() and sha(offline_entry)=='1cb10886afba26bfcf45fea21f78c73fd2a16ec130d782f7f8612080fcc14b16', "Unexpected offline start helper"
offline_entry.unlink()
files={p.relative_to(root).as_posix():sha(p) for p in root.rglob('*') if p.is_file()}
assert len(files)==1276 and 'OpenTzar.exe' in files
m=dict(version='WMP-1.7.28 MULTI FINAL RC2',channel='TESTOWY',mod_switches=True,
 full_url='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/wmp-public-1-7-28/OpenTzar_WMP_1_7_28_Windows_x64.zip',
 full_sha256=expected, files=files, notes='Izolowany kandydat multiplayera. Bez aktualizacji publicznej.')
(root/'.ot-launcher-manifest.json').write_text(json.dumps(m,ensure_ascii=False),encoding='utf-8')
print('Pinned WMP-1.7.28 resources + reviewed client:',len(files),files['OpenTzar.exe'])
# Source code for the CI build remains in the repository, not the player installer.
shutil.rmtree('package/src')
payload=Path('package')
manifest={p.relative_to(payload).as_posix():sha(p) for p in payload.rglob('*') if p.is_file()}
assert all(x in manifest for x in ('OpenTzar-FINAL-RC2.exe','Game/OpenTzar.exe','opentzar_direct_transport.dll','Game/.ot-launcher-manifest.json','ui/portal.js'))
assert not any(p.lower().endswith(('/server.exe','/verify13.exe')) for p in manifest)
Path('client-review-files.json').write_text(json.dumps({'files':manifest},ensure_ascii=False),encoding='utf-8')
print('Client manifest only:',len(manifest))

