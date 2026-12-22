import argparse, hashlib, json, pathlib, re, zipfile
p=argparse.ArgumentParser()
for k in ('zip','tag','version','channel','channel-tag','out'): p.add_argument('--'+k,required=True)
p.add_argument('--previous');a=p.parse_args()
out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
base='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/'
def digest(b):return hashlib.sha256(b).hexdigest()
def valid(n):return not(n.startswith('/') or '\\' in n or ':' in n or any(v in ('','.','..') or v.endswith(('.',' ')) for v in n.split('/')))
assert a.channel in ('TESTOWY','PUBLICZNY')
assert a.channel!='TESTOWY' or a.version.startswith('TEST')
with zipfile.ZipFile(a.zip) as z:
 names=[i.filename for i in z.infolist() if not i.is_dir()]
 assert all(valid(n) for n in names) and len({n.lower() for n in names})==len(names)
 assert 'OpenTzar.exe' in names and '.ot-launcher-manifest.json' not in names
 files={n:digest(z.read(n)) for n in sorted(names)}
 notes="Cienie dla 36 jednostek z modu Mitologiczne Wrota. Poprawiliśmy ich kształt i ułożenie przy łapach, stopach i kopytach. Skrzydła rzucają cień w locie, a Kelpie, Jaszczuroczłek, Kim Quy, Marid i Wodnik mają też cienie na wodzie. Zmiana obejmuje 245 arkuszy animacji w ośmiu kierunkach. Statystyki i zasady walki pozostają bez zmian. Zaktualizujcie grę na kanale publicznym. Mod włączycie w launcherze 0.20 w zakładce Mody, a rodzaje Wrót wybierzecie w konfiguracji mapy losowej."
 m=dict(version=a.version,channel=a.channel,mod_switches='opentzar-mod-switches.json' in names,full_url=base+a.tag+'/'+pathlib.Path(a.zip).name,full_sha256=digest(pathlib.Path(a.zip).read_bytes()),files=files,notes=notes)
 if a.previous and pathlib.Path(a.previous).is_file():
  old=json.loads(pathlib.Path(a.previous).read_text(encoding='utf-8-sig'))
  if old.get('channel')==a.channel and old['version']!=a.version:
   name='delta-'+re.sub(r'[^A-Za-z0-9._-]','_',old['version'])+'-to-'+re.sub(r'[^A-Za-z0-9._-]','_',a.version)+'-'+m['full_sha256'][:12]+'.zip'
   d=out/name
   with zipfile.ZipFile(d,'w',zipfile.ZIP_DEFLATED) as dz:
    for n,h in files.items():
     if old['files'].get(n)!=h:dz.writestr(n,z.read(n))
   if d.stat().st_size<pathlib.Path(a.zip).stat().st_size:m.update(delta_from=old['version'],delta_url=base+a.channel_tag+'/'+name,delta_sha256=digest(d.read_bytes()))
   else:d.unlink()
 (out/'update.json').write_text(json.dumps(m,ensure_ascii=False,indent=2),encoding='utf-8')
