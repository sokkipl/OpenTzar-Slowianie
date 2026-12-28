from pathlib import Path
import subprocess,sys,hashlib,shutil
core=Path("core")
for file,digest in {
 "OpenTzar-TEST30.exe":"cad4f27b658c4353df4205a2a6b41b217aafc3e5117e9c74911681e3239cc94c",
 "retzar.exe":"7deb04e68e7f1c9c38f76c475ab6b3e35dfe67ae5209ace05a603418e085e06f",
 "server.exe":"bff9ba2377eef5151848a5fde04a286e879bce81112ec0889ea58a6fdca9e683",
 "verify13.exe":"592c1f310ea19ee1f278060a063042b9c79b43a368dc41b05d68d98b92d09e11"}.items():
 assert hashlib.sha256((core/file).read_bytes()).hexdigest()==digest,file
src=core/"src"
src.mkdir()
b=(core/'OpenTzar-TEST30.exe').read_bytes()
assert b[44492:47118]==(core/'ui/stone.jpg').read_bytes()
assert b[47124:47126]==b'\xff\xd8' and b[54274:54276]==b'\xff\xd9'
(src/'footer.jpg').write_bytes(b[47124:54276])
(core/'OpenTzar-TEST30.exe').unlink()
(core/'README.md').unlink(missing_ok=True)
subprocess.run([sys.executable,'Online30/patch.py','stable/diagnostics/editor-public/StoneLauncher018.cs'],check=True)
def write(p,s):p.write_bytes(s.replace('\r\n','\n').replace('\n','\r\n').encode('utf-8-sig'))
s=Path('Stone30.cs').read_text(encoding='utf-8-sig')
s=s.replace('"OpenTzar","Player-TEST30"','"OpenTzar","Profiles35",Environment.GetEnvironmentVariable("OT33_SEAT")??"0"')
s=s.replace('prefs=LoadPrefs();','prefs=LoadPrefs();prefs.path=Environment.GetEnvironmentVariable("OT13_SOURCE");')
s=s.replace('if(smoke30)Open30(false);','Open30(Seat35==3);')
s=s.replace('if(page==1||page==4)','if(page==1||page==4)')
s=s.replace('TEST30','TEST35')
assert 'Open30(Seat35==3)' in s and 'Profiles35' in s
write(src/'Stone.cs',s)
s=Path('Online30/Portal.cs').read_text()
s=s.replace('static bool smoke30;', '''static bool smoke30;
 static int Seat35 {get{return int.Parse(Environment.GetEnvironmentVariable("OT33_SEAT")??"0");}}
 static bool Twin35 {get{return Host30=="127.0.0.1:18762" && Environment.GetEnvironmentVariable("OT33_PAIR")=="1";}}''')
s=s.replace('Test=smoke30','Test=smoke30,Pair=Twin35,Seat=Seat35')
s=s.replace('Local=String.IsNullOrEmpty(Host30)','Local=String.IsNullOrEmpty(Host30)||Twin35')
s=s.replace('op=="mail"&&String.IsNullOrEmpty(Host30)','op=="mail"&&(String.IsNullOrEmpty(Host30)||Twin35)')
s=s.replace('Path.Combine(Data30,"skrzynka-testowa.txt")','Path.Combine(Twin35?Path.GetDirectoryName(CA30):Data30,"skrzynka-testowa.txt")')
s=s.replace('Text="OpenTzar   •   Multiplayer V6   •   TEST30"', 'Text="OpenTzar TEST35   •   "+(Seat35==3?"TV Tzar":"Gracz "+Seat35)')
s=s.replace('await Task.Run(()=>c.WaitForExit());return c.ExitCode;', '''await Task.Run(()=>c.WaitForExit());
    File.AppendAllText(Path.Combine(Environment.GetEnvironmentVariable("OT35_RUN"),"wynik-"+Seat35+".txt"),DateTime.Now.ToString("s")+"  kod gry "+c.ExitCode+Environment.NewLine);
    return c.ExitCode;''')
s=s.replace('TEST30','TEST35')
write(src/'Portal.cs',s)
write(src/'Pair.cs',Path('Online34/Pair35.cs').read_text())
s=Path('Online30/portal.js').read_text().replace('TEST30','TEST35')
s=s[:s.index(' if(session.Test){',s.index('async function init30'))]+"""
 if(!session.Pair||session.Nick)return
 busy=true
 try{
  const k=session.Seat,Nick=['','Woj','Zerca','Kruk'][k]+Math.floor(Math.random()*1e7)
  const wait=()=>new Promise(r=>setTimeout(r,350))
  async function until(f){
   for(let i=0;i<100;i++){if(await f())return;await wait()}
   throw Error('Brak odpowiedzi drugiego launchera')
  }
  await cmd('auth:1')
  $('nick').value=Nick;$('email').value=Nick.toLowerCase()+'@example.test';$('password').value=crypto.randomUUID()
  await cmd('send');await wait();await cmd('read');await cmd('authenticate')
  if(!session.Nick)throw Error('Nie udało się utworzyć konta lokalnego')
  if(k===3){
   await cmd('go:tv')
   if(!session.Test){note('Po rozpoczęciu meczu kliknij Szukaj, a potem Obserwuj.');return}
  }else{
   await cmd('go:lobby')
   if(k===1){
    $('size').value='0';$('civ').value='4'
    await cmd('create')
    await until(async()=>{await roomOp('poll');return room.Players.length===2})
    $('line').value='Zażółć gęślą jaźń'
    await cmd('chat')
    await until(async()=>{await roomOp('poll');return room.Chat.some(x=>x.includes('Łódź'))})
   }else{
    await until(async()=>{await render();return data.length===1})
    $('civ').value='1'
    await cmd('enter:0')
    await until(async()=>{await roomOp('poll');return room.Chat.some(x=>x.includes('Zażółć gęślą jaźń'))})
    $('line').value='Łódź'
    await cmd('chat')
    await wait();await wait();await wait()
   }
   if(!session.Test){note('Gracz '+k+' • Kliknij Gotowy w obu oknach, aby rozpocząć 1v1.');return}
  }
  await rpc('passed')
 }finally{busy=false}
}
init30().catch(e=>{note(e.message);if(session?.Test)rpc('failed',{Info:e.message})})
"""
write(core/'ui/portal.js',s)
shutil.copyfile('Online30/style.css',core/'ui/style.css')
write(core/'ui/index.html',(core/'ui/index.html').read_text().replace('TEST30','TEST35'))
shutil.copyfile('Online34/start.cmd',core/'START_TEST35.cmd')
