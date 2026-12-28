use std::{io::{Read,Write},net::TcpStream,sync::{Mutex,mpsc},time::Duration};
use crate::{gameplay::{self,Request,Catalog},simulation::Simulation,world::{MissionWorld,GameSetup,KingdomChoice,ObjectLibrary},map::MapGrid};
type Start=(u64,usize,u8);
struct Session {
    tv:Tv21,position:usize,
    custom:serde_json::Value,side:usize,colors:Vec<u8>,views:Views,secure:bool,roster:Vec<(String,u8)>, replay:u64, voted:bool, token:String, status:Vec<[i64;4]>, unacked:std::collections::BTreeMap<u64,Vec<u8>>,
    last:std::time::Instant, reconnect:Option<std::time::Instant>,
    rx:mpsc::Receiver<Result<TcpStream,String>>,socket:Option<TcpStream>,buf:Vec<u8>,out:Vec<u8>,
    slot:u8,count:usize,tick:u64,sent:bool,pending:Vec<Request>,failed:Option<String>
}
static NET:Mutex<Option<Session>>=Mutex::new(None);
pub fn cancel(){*NET.lock().unwrap()=None;}
pub fn busy()->bool{NET.lock().unwrap().is_some()}
pub fn slot()->u8{NET.lock().unwrap().as_ref().map_or(0,|s|s.slot)}
pub fn join(size:usize){enter(size,serde_json::Value::Null)}
pub fn enter(size:usize,req:serde_json::Value){
    let secure=!req.is_null();

    *NET.lock().unwrap()=Some(Session{tv:Tv21{live:req["Action"]=="spectate",..Default::default()},position:0,custom:serde_json::Value::Null,side:128,colors:vec![],views:Views::default(),secure,roster:vec![],replay:0,voted:false,rx:connect_after(0,secure),token:String::new(),status:vec![],unacked:Default::default(),last:std::time::Instant::now(),reconnect:None,socket:None,slot:0,count:size*2,buf:vec![],out:if secure{format!("{req}\n").into_bytes()}else{format!("[\"OT09\",{}]\n",size).into_bytes()},tick:0,sent:false,pending:vec![],failed:None});
 }
pub fn bridge()->crate::Result<TcpStream>{
    use std::{process::{Command,Stdio,Child},io::BufRead};
    static HELPER:Mutex<Option<(Child,u16,String)>>=Mutex::new(None);
    let mut helper=HELPER.lock().unwrap();
    if let Some((child,_,_))=helper.as_mut() && child.try_wait()?.is_some(){*helper=None;}
    if helper.is_none(){
        let base=std::env::current_exe()?.parent().unwrap().to_owned();
        let mut cmd=Command::new(base.join(if cfg!(windows){"server.exe"}else{"server"}));
        #[cfg(windows)] {use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
        let mut child=cmd.current_dir(base).arg("-bridge").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let mut line=String::new();
        std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut line)?;
        let (port,key):(u16,String)=serde_json::from_str(&line)?;
        *helper=Some((child,port,key));
    }
    let (_,port,key)=helper.as_ref().unwrap();
    let mut sock=TcpStream::connect((std::net::Ipv4Addr::LOCALHOST,*port))?;
    sock.set_nodelay(true)?;writeln!(sock,"{key}")?;
    Ok(sock)
}
fn connect_after(ms:u64,secure:bool)->mpsc::Receiver<Result<TcpStream,String>>{
    let (tx,rx)=mpsc::channel();
    std::thread::spawn(move||{
        std::thread::sleep(Duration::from_millis(ms));
        let result=(||->crate::Result<TcpStream>{
            if secure{let stream=bridge()?;stream.set_nonblocking(true)?;return Ok(stream)}
            let host=std::env::var("OT_SERVER").unwrap_or_else(|_|"127.0.0.1".into());
            let addr=if let Ok(port)=std::env::var("OT10_PORT"){std::net::SocketAddr::new("127.0.0.1".parse()?,port.parse()?)}else{std::net::SocketAddr::new(host.parse()?,18761)};
            if !(addr.ip().is_loopback()||matches!(addr.ip(),std::net::IpAddr::V4(v) if v.is_private())){return Err("Tylko LAN".into())}
            let mut stream=TcpStream::connect_timeout(&addr,Duration::from_secs(5))?;
            stream.set_nodelay(true)?;
            if std::env::var_os("OT10_PORT").is_some(){writeln!(stream,"{}",std::env::var("OT10_LOCAL")?)?;}
            stream.set_nonblocking(true)?;
            Ok(stream)
        })();
        let _=tx.send(result.map_err(|_|"Brak połączenia z serwerem LAN".to_owned()));
    });
    rx
}
impl Session {
 fn line(&mut self)->crate::Result<Option<Vec<u8>>>{
    if self.socket.is_none(){
        match self.rx.try_recv(){
            Ok(s)=>self.socket=Some(s?),
            Err(mpsc::TryRecvError::Empty)=>return Ok(None),
            Err(_)=>return Err("Błąd połączenia".into())
        }
    }
    let stream=self.socket.as_mut().unwrap();
    while !self.out.is_empty(){
        match stream.write(&self.out){
            Ok(0)=>return Err("Rozłączono".into()),
            Ok(n)=>{self.out.drain(..n);},
            Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>return Ok(None),
            Err(e)=>return Err(e.into())
        }
    }
    let mut tmp=[0;8192];
    loop {
        if let Some(i)=self.buf.iter().position(|&b|b==10){let mut line:Vec<u8>=self.buf.drain(..=i).collect();line.pop();return Ok(Some(line))}
        if self.buf.len()>1200000{return Err("Za duża ramka".into())}
        match stream.read(&mut tmp){
            Ok(0)=>return Err("Koniec połączenia".into()),
            Ok(n)=>self.buf.extend_from_slice(&tmp[..n]),
            Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>return Ok(None),
            Err(e)=>return Err(e.into())
        }
    }
 }
}
pub fn position20()->usize{NET.lock().unwrap().as_ref().map_or(0,|s|s.position)}
pub fn poll()->crate::Result<Option<Start>>{
    let mut lock=NET.lock().unwrap();
    let Some(s)=lock.as_mut() else{return Ok(None)};
    if s.slot!=0{return Ok(None)}
    let Some(line)=s.line()? else{return Ok(None)};
    if line.starts_with(b"[-21,"){
        let (_,remaining):(i32,u64)=serde_json::from_slice(&line)?;
        s.tv.wait=Some(remaining);return Ok(None)
    }
    if line.starts_with(b"[-20,"){
        let (_,pos):(i32,usize)=serde_json::from_slice(&line)?;
        s.position=pos;return Ok(None)
    }
    if line==b"[-7]"{return Err("Blokada rankingu po wyjściu (5 minut)".into())}
    if line==b"[-3]"{return Err("Odmowa logowania, kolejki lub powrotu".into())}
    let mut line=line;
    if let Ok(mut row)=serde_json::from_slice::<Vec<serde_json::Value>>(&line) && row.len()==9{
        s.custom=row.pop().unwrap();
        line=serde_json::to_vec(&row)?;
    }
    let (seed,count,slot,key):(u64,usize,u8,String)=if let Ok((a,b,c,d,roster,replay,side,colors))=serde_json::from_slice::<(u64,usize,u8,String,Vec<(String,u8)>,u64,usize,Vec<u8>)>(&line){
        if roster.len()!=b||colors.len()!=b||!matches!(side,64|96|128|192|256|384|512){return Err("Skład".into())}
        s.roster=roster;s.replay=replay;s.side=side;s.colors=colors;(a,b,c,d)
    }else if let Ok((a,b,c,d,roster,replay))=serde_json::from_slice::<(u64,usize,u8,String,Vec<(String,u8)>,u64)>(&line){
        if roster.len()!=b{return Err("Skład".into())}
        s.roster=roster;s.replay=replay;(a,b,c,d)
    }else{serde_json::from_slice(&line)?};
    let start=(seed,count,slot);if key=="watch"{s.replay=0;}s.token=key;
    if (2..=8).contains(&count) && (s.custom["Players"].as_u64()==Some(count as u64)||s.replay>0||s.token=="watch"){s.count=count;}
    if start.1!=s.count || !(1..=s.count as u8).contains(&start.2){return Err("Zła konfiguracja".into())}
    s.slot=start.2;
    Ok(Some(start))
}
pub fn setup(n:usize)->GameSetup{
 let lock=NET.lock().unwrap();
 let roster=lock.as_ref().map(|s|s.roster.as_slice()).unwrap_or_default();
 let mut setup=roster_setup(n,roster);
 if let Some(s)=lock.as_ref(){for (k,&color) in setup.kingdoms.iter_mut().zip(&s.colors){k.color=color;}}
 setup
}
pub fn apply30(setup:&mut GameSetup,seed:u64,biomes:&[(String,String)],scripts:&[(String,String)]){
 let guard=NET.lock().unwrap();
 let Some(s)=guard.as_ref() else{return};
 let v=&s.custom;if v.is_null(){return}
 let n=|k:&str|v[k].as_u64().unwrap_or_default() as usize;
 let b=|k:&str|v[k].as_bool().unwrap_or_default();
 let terrain=n("Terrain").checked_sub(1).unwrap_or_else(||seed as usize%biomes.len().max(1));
 setup.random_biome=biomes.get(terrain).map(|p|p.0.clone());
 setup.ai_resign=b("Resign");
 setup.options=Some(crate::world::GameRules{
    no_fog:!b("Fog"),explored:b("Explored"),population:n("Pop"),difficulty:n("Level"),
    game_type:n("Game"),victory:n("Win"),victory_limit:n("Limit") as u32,resource_level:n("Resources"),ai_resign:b("Resign")
 });
 setup.random_generation=Some(crate::random_map::Options{
    kind:n("Shape"),map_resources:n("Deposits"),guarded:b("Guarded"),animals:b("Animals"),
    items:b("Items"),cliffs:b("Cliffs"),gateways:b("Gateways")
 });
 for (i,k) in setup.kingdoms.iter_mut().enumerate(){
    if let Some(j)=v["Scripts"][i].as_u64() && let Some(p)=scripts.get(j as usize){k.ai=p.0.clone();}
 }
}
pub fn side()->usize{NET.lock().unwrap().as_ref().map_or(128,|s|s.side)}
pub fn roster_setup(n:usize,roster:&[(String,u8)])->GameSetup{
 GameSetup{players:Some(n),human:Some(0),kingdoms:(0..n).map(|record|KingdomChoice{
    record,color:record as u8+1,team:1+(record>=n.div_ceil(2)) as u8,civilization:roster.get(record).map(|p|p.1),name:Some(roster.get(record).map(|p|p.0.clone()).unwrap_or_else(||format!("Gracz {}",record+1))),..Default::default()
 }).collect(),..Default::default()}
}
pub fn viewpoint(m:&mut MissionWorld,k:u8){
 for (i,p) in m.kingdoms.iter_mut().enumerate(){p.computer=i+1!=k as usize;}
}
pub fn frame(sim:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,lib:&ObjectLibrary,c:&Catalog,requests:Vec<Request>)->crate::Result<bool>{
 let mut lock=NET.lock().unwrap();
 let s=lock.as_mut().ok_or("Brak sesji")?;
 if s.failed.is_some(){return Ok(false)}
 let result=(||->crate::Result<bool>{
    let watching=s.token=="watch";
    if watching{
        if s.tv.start.is_none(){s.tv.start=Some(Box::new((sim.clone(),m.clone(),g.clone())));}
        if !s.tv.fast&&s.tv.seek<=s.tick&&s.tv.due.is_some_and(|t|t>std::time::Instant::now()){return Ok(false)}
    }
    if !watching&&s.tick>=s.replay{s.pending.extend(requests.into_iter().filter(|r|r.cheat.is_none()&&r.order!="cheat").take(64-s.pending.len()));}
    if !watching && !s.sent && s.tick<s.replay && s.tick%20==0{
        writeln!(s.out,"{}",serde_json::json!({"Tick":s.tick,"Replaying":true}))?;
        s.sent=true;
    }
    if !watching && !s.voted && !s.sent && s.tick>=s.replay{
        if s.tick==0{s.last=std::time::Instant::now();}

        let mut h=blake3::Hasher::new();
        if s.tick%20==0 {
            for o in &m.objects{h.update(&[o.owner]);for v in [o.id,o.x,o.y,o.health,o.class as u16]{h.update(&v.to_le_bytes());}}
            for k in &m.kingdoms{for r in k.resources{h.update(&r.to_le_bytes());}}
        }
        let mut line=serde_json::to_vec(&serde_json::json!({"Tick":s.tick,"Hash":if s.tick%20==0{h.finalize().to_hex().to_string()}else{String::new()},"Orders":s.pending}))?;
        line.push(10);
        if line.len()>131072{return Err("Za dużo danych rozkazu".into())}
        s.out.extend_from_slice(&line);
        if !s.pending.is_empty() || s.tick%20==0{s.unacked.insert(s.tick,line);}
        s.pending.clear();s.sent=true;
    }
    let idle=if s.voted{s.last.elapsed().as_secs().saturating_sub(3650)}else{s.last.elapsed().as_secs()};
    let cached=watching&&(s.tick as usize)<s.tv.history.len();
    let line=if cached{s.tv.history[s.tick as usize].clone()}else{match s.line(){
        Ok(Some(line))=>line,
        Ok(None) if watching=>return Ok(false),
        Err(e) if watching=>return Err(e),
        // Recover a stalled live stream sooner. Keep the queue, initial sync,
        // verifier and subsequent reconnect attempts on their original limits.
        Ok(None) if idle<if s.tick==0{120}else if !s.voted && s.reconnect.is_none() && s.tick>=s.replay && s.tick>=120{3}else{6}=>return Ok(false),
        _=>{
            let since=*s.reconnect.get_or_insert_with(std::time::Instant::now);
            if since.elapsed().as_secs()>=60{return Err("Upłynął czas na powrót".into())}
            s.socket=None;s.buf.clear();
            s.out=serde_json::to_vec(&("resume09",&s.token,s.tick))?;
            s.out.push(10);
            for b in s.unacked.values(){s.out.extend_from_slice(b);}
            s.rx=connect_after(350,s.secure);s.last=std::time::Instant::now();
            return Ok(false);
        }
    }};
    if watching&&line.starts_with(b"[-22,"){
        let (_,msg):(i32,String)=serde_json::from_slice(&line)?;
        s.tv.chat=Some(msg);return Ok(false)
    }
    if line==b"[-6,1]"||line==b"[-6,2]"{
        let team=1+(s.slot as usize-1)/(s.count.div_ceil(2));
        let won=team==(line[4]-b'0') as usize;
        sim.gameplay.script.over=Some((won,sim.ticks*gameplay::TICK_MS));
        sim.gameplay.script.end_text=if won{"Wygrana walkowerem"}else{"Przegrana walkowerem"}.to_owned();
        s.failed=Some("Walkower".into());
        return Ok(false)
    }
    if line==b"[-9]"&&watching{
        if sim.gameplay.script.over.is_none(){sim.gameplay.script.over=Some((false,sim.ticks*gameplay::TICK_MS));}
        sim.gameplay.script.end_text="Koniec powtórki".into();
        s.failed=Some("Mecz zakończony".into());return Ok(false)
    }
    if line==b"[-25]" && s.voted {
        s.failed=Some("Wynik w trakcie weryfikacji".into());
        return Ok(false)
    }
    if line==b"[-4]"{s.failed=Some("Mecz zakończony".into());return Ok(false)}
    if line==b"[-8]"{return Err("Nie potwierdzono meczu. Elo bez zmian".into())}
    if line==b"[-5]"{return Err("Błąd zapisu wyniku".into())}
    if line==b"[-1]"{return Err("Utrata synchronizacji".into())}
    if line==b"[-2]"{return Err("Sesja wygasła".into())}
    if s.voted{return Ok(false)}
    let (tick,batch,status):(i64,Vec<(u8,Request)>,Vec<[i64;4]>)=serde_json::from_slice(&line)?;
    if status.len()!=s.count{return Err("Niepoprawny skład".into())}
    let ack=status[s.slot as usize-1][3];
    s.unacked.retain(|&t,_|t as i64>ack);
    s.last=std::time::Instant::now();s.reconnect=None;
    s.status=status;
    if tick!=s.tick as i64{return Err("Utrata synchronizacji".into())}
    if watching{
        if let Some(f)=s.tv.fog.take(){sim.fog=f;}
        if !cached&&s.tv.bytes+line.len()<=128*1024*1024&&s.tv.history.len()==s.tick as usize{
            s.tv.bytes+=line.len();s.tv.history.push(line);
        }
        let now=std::time::Instant::now();
        s.tv.due=Some(if s.tv.fast||s.tv.seek>s.tick{now}else{s.tv.due.unwrap_or(now).max(now-Duration::from_millis(100))+Duration::from_millis(50)});
    }
    advance14(&mut s.views,sim,m,g,lib,c,s.tick,s.slot,batch,&s.status);
    if watching&&s.tv.reveal{
        s.tv.fog=Some(sim.fog.clone());sim.fog.explore_all();
        sim.fog.reveal((g.side/2) as i32,(g.side/2) as i32,g.side as i32);
    }
    if !watching && !s.roster.is_empty() && !s.voted && sim.gameplay.script.over.is_some(){
        let lost=|team:usize| (1..=s.count).filter(|i|(i-1)/(s.count.div_ceil(2))==team).all(|i|sim.gameplay.script.kingdoms[i].defeated);
        if lost(0)!=lost(1){
            let winner=if lost(0){2}else{1};
            let data=final14(sim,m)?;
            let packet=serde_json::json!({"Tick":s.tick+1,"Pending25":true,"Hash":blake3::hash(&data).to_hex().to_string(),"Winner":winner});
            writeln!(s.out,"{}",packet)?;
            s.voted=true;
            if let Some(mut extra)=s.line()?{extra.push(10);extra.append(&mut s.buf);s.buf=extra;}
        }
    }
    viewpoint(m,s.slot);
    s.sent=false;s.tick+=1;Ok(true)
 })();
 if let Err(e)=&result{s.failed=Some(e.to_string());s.socket=None}
 result
}

// Drain a burst in order, never predict frames or fast-forward live TV.
pub fn buffered_live28()->bool {
    NET.lock().unwrap().as_ref().is_some_and(|s| {
        s.slot!=0 && s.token!="watch" && !s.voted && s.failed.is_none()
        && s.reconnect.is_none() && s.tick>=s.replay && s.buf.contains(&10)
    })
}
pub fn replaying()->bool{
 NET.lock().unwrap().as_ref().is_some_and(|s|s.tick<s.replay||s.token=="watch"&&(s.tv.fast||s.tick<s.tv.seek))
}
pub fn latency()->String{
 let lock=NET.lock().unwrap();
 let Some(s)=lock.as_ref() else{return String::new()};
 if s.token=="watch"{return s.tv.info.clone()}
 if s.reconnect.is_some(){return "Ponowne łączenie...".into()}
 s.status.iter().enumerate().map(|(i,p)|format!("G{} {}",i+1,match p[2]{
  1=>"brak".to_owned(),2=>"AI".to_owned(),_=>format!("{}ms",p[0])
 })).collect::<Vec<_>>().join("  ")
}

#[cfg(test)]
pub fn interrupt_test(){
 let lock=NET.lock().unwrap();
 lock.as_ref().unwrap().socket.as_ref().unwrap().shutdown(std::net::Shutdown::Both).unwrap();
}

pub fn pending25()->bool{NET.lock().unwrap().as_ref().is_some_and(|s|s.failed.as_deref()==Some("Wynik w trakcie weryfikacji"))}
pub fn ended()->bool{NET.lock().unwrap().as_ref().is_some_and(|s|matches!(s.failed.as_deref(),Some("Walkower"|"Mecz zakończony"|"Wynik w trakcie weryfikacji")))}

use crate::simulation::{Fog,Memory};
type View=(Fog,std::collections::BTreeMap<usize,Memory>);
#[derive(Default)]
pub struct Views{current:u8, stored:Vec<View>}
impl Views{
 fn show(&mut self,sim:&mut Simulation,m:&mut MissionWorld,k:u8){
    if self.current!=k {
        let v=&mut self.stored[(self.current-1) as usize];
        std::mem::swap(&mut sim.fog,&mut v.0);
        std::mem::swap(&mut sim.memory,&mut v.1);
        let v=&mut self.stored[(k-1) as usize];
        std::mem::swap(&mut sim.fog,&mut v.0);
        std::mem::swap(&mut sim.memory,&mut v.1);
        self.current=k;
    }
    viewpoint(m,k);
 }
}
pub fn first_view(sim:&mut Simulation,m:&mut MissionWorld,side:usize,k:u8){
    m.game_rules.no_fog=false;m.game_rules.explored=false;
    viewpoint(m,k);sim.memory.clear();sim.fog=Fog::new(side);
    sim.refresh_visibility(m,None);
}
pub fn final14(sim:&Simulation,m:&MissionWorld)->crate::Result<Vec<u8>>{
 Ok(serde_json::to_vec(&(&m.objects,&sim.gameplay.script.kingdoms,crate::record13::state(sim,m)))?)
}
pub type Frame14=(u64,Vec<(u8,Request)>,Vec<[i64;4]>);
pub fn advance14(views:&mut Views,sim:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,lib:&ObjectLibrary,c:&Catalog,tick:u64,slot:u8,batch:Vec<(u8,Request)>,status:&[[i64;4]]){
 let count=status.len();
 if views.current==0{
    views.stored=(0..count).map(|_|(Fog::new(g.side),Default::default())).collect();
    views.current=1;
    first_view(sim,m,g.side,1);
    for k in 2..=count as u8{views.show(sim,m,k);sim.refresh_visibility(m,None);}
 }
 views.show(sim,m,1);
    if tick==0 {let _=gameplay::ai::command(sim,m,1,"off");}
    sim.gameplay.selected.clear();
    for (owner,r) in batch{
        if owner==0||owner as usize>count||r.order=="cheat"||r.cheat.is_some()||r.selected.is_empty()||
           r.selected.iter().any(|&i|m.objects.get(i).is_none_or(|o|o.owner!=owner))||
           r.target.into_iter().chain(r.origin).chain(r.targets.iter().copied()).any(|i|i>=m.objects.len())||
           r.cell.iter().chain(r.waypoints.iter()).any(|p|p.iter().any(|&v|v as usize>=g.side)){continue}
        views.show(sim,m,owner);
        let _=gameplay::issue(sim,m,g,lib,c,&r);
    }
    views.show(sim,m,1);
    for (i,p) in status.iter().enumerate(){
        if p[2]==2 && !gameplay::ai::controls(sim,i as u8+1){
            let _=gameplay::ai::command(sim,m,i as u8+1,"full");
            #[cfg(test)] println!("TAKEOVER {} {} {}",tick,i+1,gameplay::ai::controls(sim,i as u8+1));
        }
    }
    #[cfg(test)] if tick%20==0 {println!("NET {} {:?}",tick,status);}
    sim.speed=10;
    gameplay::advance(sim,m,g,lib,c,Duration::from_millis(50),10,true);
    // The common simulation steps from seat 1. The end screen is local.
    if let Some((_,at))=sim.gameplay.script.over {
        let standing=&sim.gameplay.script.kingdoms;
        let lost=|team:usize| (1..=count).filter(|i|(i-1)/(count.div_ceil(2))==team).all(|i|standing[i].defeated);
        if lost(0)||lost(1){
            sim.gameplay.script.over=Some((!lost((slot as usize-1)/(count.div_ceil(2))),at));
        }else if standing[1].defeated{
            sim.gameplay.script.over=None;
        }
    }

 // The map is immutable while swapping viewpoints. Share only the object
 // indices and footprints, never the fog or remembered enemy buildings.
 let indices=sim.visibility_indices25(m);
 for k in 2..=count as u8{views.show(sim,m,k);sim.refresh_view25(m,None,&indices);}
 views.show(sim,m,slot);
}

#[derive(Default)]
struct Tv21{
 live:bool,wait:Option<u64>,start:Option<Box<(Simulation,MissionWorld,MapGrid)>>,
 history:Vec<Vec<u8>>,bytes:usize,seek:u64,fast:bool,reveal:bool,stats:usize,
 due:Option<std::time::Instant>,fog:Option<Fog>,chat:Option<String>,info:String,
}
pub fn wait21()->Option<u64>{NET.lock().unwrap().as_ref().and_then(|s|s.tv.wait)}
pub fn watching21()->bool{NET.lock().unwrap().as_ref().is_some_and(|s|s.token=="watch")}
pub fn controls21(sim:&mut Simulation,m:&mut MissionWorld,g:&mut MapGrid,lib:&ObjectLibrary,keys:[bool;5],said:&[String])->Option<String>{
 let mut guard=NET.lock().unwrap();
 let s=guard.as_mut()?;
 if s.token!="watch"{return None}
 let tv=&mut s.tv;
 if tv.live{
  for line in said{
   let line:String=line.chars().filter(|v|!v.is_control()&&*v!='|').take(64).collect();
   if !line.trim().is_empty()&&s.out.len()<2048{let _=writeln!(s.out,"{}",serde_json::json!({"Chat":line}));}
  }
 }
 if keys[0]{s.slot=s.slot%s.count as u8+1;}
 if keys[1]{tv.reveal=!tv.reveal;}
 if keys[2]{tv.stats=(tv.stats+1)%3;}
 if keys[3]&&s.tick>0{
  if s.tick as usize>tv.history.len(){return Some("TV • przekroczono bufor cofania".into())}
  if let Some(original)=&tv.start{
   tv.seek=s.tick.saturating_sub(600);
   (*sim,*m,*g)=(**original).clone();
   s.tick=0;s.views=Views::default();tv.fog=None;tv.fast=false;tv.due=None;
  }
 }
 if keys[4]{tv.fast=!tv.fast;}
 if keys.iter().any(|&v|v)||tv.info.is_empty()||s.tick%100==99{
  let k=s.slot;
  let king=&m.kingdoms[k as usize-1];
  let name=&s.roster[k as usize-1].0;
  let (pop,cap)=gameplay::population(m,lib,k);
  let units=m.objects.iter().filter(|o|o.owner==k&&crate::world::class::is_unit(o.class));
  let army=units.clone().filter(|o|o.health>0&&o.class!=crate::world::class::PEON).count();
  let dead=units.filter(|o|o.health==0).count();
  let detail=match tv.stats{
    0=>format!("Ludność {pop}/{cap} · wojsko {army} · polegli {dead}"),
    1=>format!("Surowce {:?}",king.resources),
    _=>format!("Badania {:?}",m.rules[k as usize-1].initial_researches),
  };
  tv.info=format!("TV {}:{:02} · {name} · {}{} · {}",s.tick/1200,s.tick/20%60,if tv.reveal{"mapa"}else{"mgła"},if tv.fast{" >>"}else{""},detail.chars().take(78).collect::<String>());
  if keys.iter().any(|&v|v){return Some(tv.info.clone())}
 }
 tv.chat.take().map(|v|format!("Widzowie • {v}"))
}

