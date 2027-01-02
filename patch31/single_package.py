from pathlib import Path
import zipfile,json,hashlib,copy
sha=lambda b:hashlib.sha256(b).hexdigest()
old=Path('public1728.zip'); base=Path('patch31/public1728.json')
m=json.loads(base.read_text(encoding='utf-8-sig'))
assert m['version']=='WMP-1.7.28' and m['channel']=='PUBLICZNY'
assert sha(old.read_bytes())==m['full_sha256']=='72bfb8ae5dba06f3a5c75be329af92d072fa24f36bc4b337f8d484ec77d13b63'
engine=Path('package/Game/OpenTzar.exe').read_bytes()
assert sha(engine)!=m['files']['OpenTzar.exe']
name='OpenTzar_WMP_1_7_29_Windows_x64.zip'
prefix='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/'
with zipfile.ZipFile(old) as z,zipfile.ZipFile(name,'w',zipfile.ZIP_DEFLATED,compresslevel=6) as out:
 assert {f.filename for f in z.infolist() if not f.is_dir()}==set(m['files'])
 for f in z.infolist():
  if f.is_dir():continue
  b=z.read(f)
  assert sha(b)==m['files'][f.filename],f.filename
  out.writestr(f,engine if f.filename=='OpenTzar.exe' else b)
n=copy.deepcopy(m);n['files']['OpenTzar.exe']=sha(engine)
n.update(version='WMP-1.7.29',full_url=prefix+'wmp-public-1-7-29/'+name,full_sha256=sha(Path(name).read_bytes()),delta_from=m['version'])
delta='delta-WMP-1.7.28-to-WMP-1.7.29-'+n['full_sha256'][:12]+'.zip'
with zipfile.ZipFile(delta,'w',zipfile.ZIP_DEFLATED,compresslevel=6) as out:out.writestr('OpenTzar.exe',engine)
n.update(delta_url=prefix+'launcher-public-channel/'+delta,delta_sha256=sha(Path(delta).read_bytes()),notes='WMP-1.7.29: wspólny silnik dla gry jednoosobowej i multiplayer, przywrócony przycisk MULTIPLAYER, WYNIKI i poprawiony HUD. Zachowano wszystkie dane i mody WMP-1.7.28.')
with zipfile.ZipFile(name) as z:
 assert z.testzip() is None
 assert {f:sha(z.read(f)) for f in z.namelist()}==n['files']
with zipfile.ZipFile(delta) as z:assert z.namelist()==['OpenTzar.exe'] and sha(z.read('OpenTzar.exe'))==n['files']['OpenTzar.exe']
Path('update.json').write_text(json.dumps(n,ensure_ascii=False),encoding='utf-8')
print('Singleplayer full + delta EXACT same executable as multiplayer:',sha(engine))
