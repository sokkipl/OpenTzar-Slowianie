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
shutil.copyfile('build-editor/src/target/release/verify13.exe',root/'verify13.exe')
shutil.copyfile('server.exe',root/'server.exe')
files={p.relative_to(root).as_posix():sha(p) for p in root.rglob('*') if p.is_file()}
assert len(files)==1279 and 'OpenTzar.exe' in files
m=dict(version='WMP-1.7.28 MULTI FINAL RC1',channel='TESTOWY',mod_switches=True,
 full_url='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/wmp-public-1-7-28/OpenTzar_WMP_1_7_28_Windows_x64.zip',
 full_sha256=expected, files=files, notes='Izolowany kandydat multiplayera. Bez aktualizacji publicznej.')
(root/'.ot-launcher-manifest.json').write_text(json.dumps(m,ensure_ascii=False),encoding='utf-8')
print('Pinned WMP-1.7.28 resources + RC binaries:',len(files),files['OpenTzar.exe'])
