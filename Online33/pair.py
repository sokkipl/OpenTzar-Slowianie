"""Prepare two isolated local TEST33 profiles. Run only on a clean test checkout."""
from pathlib import Path
def patch(path, pairs):
    p=Path(path)
    s=p.read_text(encoding="utf-8")
    for a,b in pairs:
        assert a in s,a
        s=s.replace(a,b)
    p.write_text(s,encoding="utf-8")
patch("Online30/patch.py",[('"Player-TEST30"','"Player-TEST33"+(Environment.GetEnvironmentVariable("OT33_SEAT")=="2"?"-B":"-A")'),("TEST30","TEST33")])
patch("Online30/Portal.cs",[
(' static bool smoke30;', ''' static bool smoke30;
 static bool Second33 {get{return Environment.GetEnvironmentVariable("OT33_SEAT")=="2";}}
 static bool Twin33 {get{return Host30=="127.0.0.1:18762" && Environment.GetEnvironmentVariable("OT33_PAIR")=="1";}}
 static string Mail33 {get{return Twin33?Path.GetDirectoryName(Path.GetFullPath(CA30)):Data30;}}'''),
('Test=smoke30','Test=smoke30,Second=Second33,Pair=Twin33'),
('Local=String.IsNullOrEmpty(Host30)','Local=String.IsNullOrEmpty(Host30)||Twin33'),
('op=="mail"&&String.IsNullOrEmpty(Host30)','op=="mail"&&(String.IsNullOrEmpty(Host30)||Twin33)'),
('Path.Combine(Data30,"skrzynka-testowa.txt")','Path.Combine(Mail33,"skrzynka-testowa.txt")'),
('TEST30','TEST33')])
patch('Online30/portal.js',[('TEST30','TEST33'),("  await cmd('create');await cmd('map');", """
  if(session.Pair){
   const wait=()=>new Promise(r=>setTimeout(r,400))
   async function until(f){
    for(let i=0;i<80;i++){if(await f())return;await wait()}
    throw Error('Brak odpowiedzi drugiego launchera')
   }
   if(!session.Second){
    $('size').value='0'
    await cmd('create')
    await until(async()=>{await roomOp('poll');return room.Players.length===2})
    $('line').value='Zażółć gęślą jaźń'
    await cmd('chat')
    await until(async()=>{await roomOp('poll');return room.Chat.some(x=>x.includes('Łódź'))})
    await until(async()=>{await roomOp('poll');return room.Players.length===1})
   }else{
    await until(async()=>{await render();return data.length===1})
    await cmd('enter:0')
    await until(async()=>{await roomOp('poll');return room.Chat.some(x=>x.includes('Zażółć gęślą jaźń'))})
    $('line').value='Łódź'
    await cmd('chat')
    await wait();await wait();await wait()
   }
   await cmd('leave')
   await rpc('passed')
   return
  }
  await cmd('create');await cmd('map');""")])
patch('Online30/build.ps1',[('OpenTzar-TEST30.exe','OpenTzar-TEST33.exe')])
