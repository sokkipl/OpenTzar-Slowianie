from pathlib import Path,PurePosixPath
import hashlib,json,zipfile,stat
root=Path('package')
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
name='OpenTzar_MULTI_BETA_20270101_Windows_x64.zip'
manifest={}
for p in sorted(root.rglob('*')):
 if not p.is_file():continue
 n=p.relative_to(root).as_posix()
 assert not any(x in ('.','..','') for x in n.split('/')) and not p.is_symlink()
 assert p.suffix.lower() not in ('.wdt','.wdk','.pem','.key') and p.name.lower() not in ('accounts11.json','smoke-accounts.json','known_hosts','ready.json','source13.txt')
 manifest[n]=sha(p)
assert all(n in manifest for n in ('OpenTzar-FINAL-RC1.exe','Game/OpenTzar.exe','Game/server.exe','Game/verify13.exe','Game/.ot-launcher-manifest.json','ui/portal.js'))
assert len(manifest)<1600
with zipfile.ZipFile(name,'w',zipfile.ZIP_DEFLATED,compresslevel=5) as z:
 for n in manifest:z.write(root/n,n)
with zipfile.ZipFile(name) as z:
 assert z.testzip() is None
 assert len(z.namelist())==len(manifest)
 for n,h in manifest.items():assert hashlib.sha256(z.read(n)).hexdigest()==h,n
m={'url':'https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/multi-beta-public-channel/'+name,'sha256':sha(Path(name)),'files':manifest}
Path('beta.json').write_text(json.dumps(m,ensure_ascii=False),encoding='utf8')
print('BETA package verified',len(manifest),m['sha256'])
