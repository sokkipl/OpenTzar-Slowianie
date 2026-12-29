from pathlib import Path
import sys
root=Path(sys.argv[1])
for path in ['src/Pair.cs','src/Portal.cs','src/Stone.cs','ui/portal.js','ui/index.html','START_TEST35.cmd']:
 p=root/path
 original=p.read_bytes()
 s=original.decode('utf-8-sig').replace('TEST35 FIX1','TEST40').replace('TEST35','TEST40').replace('Profiles35','Profiles40')
 if path=='src/Pair.cs' and 'foreach(string f in new[]{' in s:
  a=s.index('foreach(string f in new[]{')
  b=s.index('   }',a)
  s=s[:a]+'if(!File.Exists(Path.Combine(src,"Tzar.exe")))throw new IOException("Wskaż oryginalny plik Tzar.exe." );\n'+s[b:]
 if path=='ui/portal.js':
  old='''<div class="bar">'+btn('change:3','''
  assert s.count(old)==1
  s=s.replace(old,'''<div class="bar ready40">'+btn('change:3',''')
  s=s.replace('Start po zapełnieniu miejsc i potwierdzeniu gotowości.', 'Start po potwierdzeniu gotowości przez wszystkich.')
 if path.endswith('.cmd'):
  p=root/'START_TEST40.cmd'
  (root/path).unlink()
 p.write_bytes(s.encode('utf-8-sig' if original.startswith(bytes.fromhex("efbbbf")) else 'utf-8'))
p=root/'ui/style.css'
with p.open('a',encoding='utf8') as f:f.write("""
/* Keep both room actions within the scroll viewport even at high DPI. */
#page:has(>.ready40){min-height:0;scroll-padding-bottom:72px;flex:1;display:flex;flex-direction:column}
#page:has(>.ready40)>*{flex:none}
#page>.ready40{position:sticky;bottom:0;z-index:3;flex-wrap:nowrap;gap:8px;
 margin-top:auto;padding:7px 5px 5px;border-top:1px solid #786140;background:#17130f;box-shadow:0 -4px 8px #0e0a07}
.ready40>span{text-align:center;color:#dbcbb1;font-size:.92em;flex:1}
.ready40 button{flex:none}
.ready40 .primary{min-width:106px}
@media(max-height:760px),(max-width:780px){.ready40>span{display:none}}
@media(max-height:590px){#session{font-size:12px}#notice{font-size:12px}#session button{padding:2px 4px;font-size:12px}}
""")
