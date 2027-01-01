from pathlib import Path
import hashlib,json,subprocess
root=Path(__file__).parent
records=json.loads((root/'markers.json').read_text())
hash=lambda b:hashlib.sha256(b).hexdigest()
raw=(root/'markers.patch').read_bytes().replace(b'\r\n',b'\n')
assert {r['path'] for r in records}=={l[6:].decode() for l in raw.splitlines() if l.startswith(b'+++ b/')}
for r in records:
 p=Path(r['path']);data=p.read_bytes().replace(b'\r\n',b'\n')
 assert hash(data)==r['before'],p;p.write_bytes(data)
for opt in (['--check'],[]):
 subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--whitespace=nowarn',*opt,'-'],input=raw,check=True)
for r in records:assert hash(Path(r['path']).read_bytes())==r['after'],r['path']
# Only bootstrap changes. Keep tested local-pair smoke flow and stable portal behavior.
def change(p,a,b):
 p=Path(p);s=p.read_text(encoding='utf-8');assert s.count(a)==1,(p,a[:80],s.count(a));p.write_text(s.replace(a,b),encoding='utf-8',newline='\n')
change('rc42/Pair.cs','  check=Array.IndexOf(args,"--check")>=0;','''  check=Array.IndexOf(args,"--check")>=0;
  if(!check)return PublicBeta.Run(args);''')
change('rc42/launcher.py','if(Environment.GetEnvironmentVariable("OT33_PAIR")=="1"||smoke30)Open30(Seat35==3);','if(Environment.GetEnvironmentVariable("OT33_PAIR")=="1"||smoke30||Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1")Open30(Seat35==3);')
change('rc42/launcher.py','FINAL RC1  •  WMP-1.7.28','BETA MULTIPLAYER  •  WMP-1.7.28')
change('rc42/Portal.cs','Profile=Profile42()};','Profile=Profile42(),PublicBeta=Environment.GetEnvironmentVariable("OT_PUBLIC_BETA")=="1"};')
change('rc42/portal.js',' let details=auth?', ' if(session.PublicBeta)auth=0;\n let details=auth?')
change('rc42/portal.js',"""tabs('auth',['Logowanie','Nowe konto','Odzyskaj konto'],auth)""","""(session.PublicBeta?'<p class="center">Publiczna beta • logowanie na konto otrzymane od administratora. Rejestracja i odzyskiwanie kont są jeszcze zamknięte.</p>':tabs('auth',['Logowanie','Nowe konto','Odzyskaj konto'],auth))""")
print('Marker and public beta bootstrap overlay verified')
