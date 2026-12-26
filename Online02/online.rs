use std::{io::{Read,Write},net::TcpStream,sync::{Mutex,mpsc},time::Duration};
use crate::{gameplay::{self,Request,Catalog},simulation::Simulation,world::{MissionWorld,GameSetup,KingdomChoice,ObjectLibrary},map::MapGrid};
type Start=(u64,usize,u8);
struct Session {
    secure:bool,roster:Vec<(String,u8)>, replay:u64, voted:bool, token:String, status:Vec<[i64;4]>, unacked:std::collections::BTreeMap<u64,Vec<u8>>,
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

    *NET.lock().unwrap()=Some(Session{secure,roster:vec![],replay:0,voted:false,rx:connect_after(0,secure),token:String::new(),status:vec![],unacked:Default::default(),last:std::time::Instant::now(),reconnect:None,socket:None,slot:0,count:size*2,buf:vec![],out:if secure{format!("{req}\n").into_bytes()}else{format!("[\"OT09\",{}]\n",size).into_bytes()},tick:0,sent:false,pending:vec![],failed:None});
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
pub fn poll()->crate::Result<Option<Start>>{
    let mut lock=NET.lock().unwrap();
    let Some(s)=lock.as_mut() else{return Ok(None)};
    if s.slot!=0{return Ok(None)}
    let Some(line)=s.line()? else{return Ok(None)};
    if line==b"[-7]"{return Err("Blokada rankingu po wyjściu (5 minut)".into())}
    if line==b"[-3]"{return Err("Odmowa logowania, kolejki lub powrotu".into())}
    let (seed,count,slot,key):(u64,usize,u8,String)=if let Ok((a,b,c,d,roster,replay))=serde_json::from_slice::<(u64,usize,u8,String,Vec<(String,u8)>,u64)>(&line){
        if roster.len()!=b{return Err("Skład".into())}
        s.roster=roster;s.replay=replay;(a,b,c,d)
    }else{serde_json::from_slice(&line)?};
    let start=(seed,count,slot);s.token=key;
    if start.1!=s.count || !(1..=s.count as u8).contains(&start.2){return Err("Zła konfiguracja".into())}
    s.slot=start.2;
    Ok(Some(start))
}
pub fn setup(n:usize)->GameSetup{
 let lock=NET.lock().unwrap();
 let roster=lock.as_ref().map(|s|s.roster.as_slice()).unwrap_or_default();
 GameSetup{players:Some(n),human:Some(0),kingdoms:(0..n).map(|record|KingdomChoice{
    record,color:record as u8+1,team:1+(record>=n/2) as u8,civilization:roster.get(record).map(|p|p.1),name:Some(roster.get(record).map(|p|p.0.clone()).unwrap_or_else(||format!("Gracz {}",record+1))),..Default::default()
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
    if s.tick>=s.replay{s.pending.extend(requests.into_iter().filter(|r|r.cheat.is_none()&&r.order!="cheat").take(64-s.pending.len()));}
    if !s.sent && s.tick<s.replay && s.tick%20==0{
        writeln!(s.out,"{}",serde_json::json!({"Tick":s.tick,"Replaying":true}))?;
        s.sent=true;
    }
    if !s.sent && s.tick>=s.replay{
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
    let idle=s.last.elapsed().as_secs();
    let line=match s.line(){
        Ok(Some(line))=>line,
        Ok(None) if idle<if s.tick==0{120}else{6}=>return Ok(false),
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
    };
    if line==b"[-6,1]"||line==b"[-6,2]"{
        let team=1+(s.slot as usize-1)/(s.count/2);
        let won=team==(line[4]-b'0') as usize;
        sim.gameplay.script.over=Some((won,sim.ticks*gameplay::TICK_MS));
        sim.gameplay.script.end_text=if won{"Wygrana walkowerem"}else{"Przegrana walkowerem"}.to_owned();
        s.failed=Some("Walkower".into());
        return Ok(false)
    }
    if line==b"[-4]"{s.failed=Some("Mecz zakończony".into());return Ok(false)}
    if line==b"[-5]"{return Err("Błąd zapisu wyniku".into())}
    if line==b"[-1]"{return Err("Utrata synchronizacji".into())}
    if line==b"[-2]"{return Err("Sesja wygasła".into())}
    let (tick,batch,status):(i64,Vec<(u8,Request)>,Vec<[i64;4]>)=serde_json::from_slice(&line)?;
    if status.len()!=s.count{return Err("Niepoprawny skład".into())}
    let ack=status[s.slot as usize-1][3];
    s.unacked.retain(|&t,_|t as i64>ack);
    s.last=std::time::Instant::now();s.reconnect=None;
    s.status=status;
    if tick!=s.tick as i64{return Err("Utrata synchronizacji".into())}
    if s.tick==0 {let _=gameplay::ai::command(sim,m,1,"off");}
    sim.gameplay.selected.clear();
    for (owner,r) in batch{
        if owner==0||owner as usize>s.count||r.order=="cheat"||r.cheat.is_some()||r.selected.is_empty()||
           r.selected.iter().any(|&i|m.objects.get(i).is_none_or(|o|o.owner!=owner))||
           r.target.into_iter().chain(r.origin).chain(r.targets.iter().copied()).any(|i|i>=m.objects.len())||
           r.cell.iter().chain(r.waypoints.iter()).any(|p|p.iter().any(|&v|v as usize>=g.side)){continue}
        viewpoint(m,owner);
        let _=gameplay::issue(sim,m,g,lib,c,&r);
    }
    viewpoint(m,1);
    for (i,p) in s.status.iter().enumerate(){
        if p[2]==2 && !gameplay::ai::controls(sim,i as u8+1){
            let _=gameplay::ai::command(sim,m,i as u8+1,"full");
            #[cfg(test)] println!("TAKEOVER {} {} {}",s.tick,i+1,gameplay::ai::controls(sim,i as u8+1));
        }
    }
    #[cfg(test)] if s.tick%20==0 {println!("NET {} {:?}",s.tick,s.status);}
    sim.speed=10;
    gameplay::advance(sim,m,g,lib,c,Duration::from_millis(50),10,true);
    // The common simulation steps from seat 1. The end screen is local.
    if let Some((_,at))=sim.gameplay.script.over {
        let standing=&sim.gameplay.script.kingdoms;
        let lost=|team:usize| (1..=s.count).filter(|i|(i-1)/(s.count/2)==team).all(|i|standing[i].defeated);
        if lost(0)||lost(1){
            sim.gameplay.script.over=Some((!lost((s.slot as usize-1)/(s.count/2)),at));
        }else if standing[1].defeated{
            sim.gameplay.script.over=None;
        }
    }
    if !s.roster.is_empty() && !s.voted && sim.gameplay.script.over.is_some(){
        let lost=|team:usize| (1..=s.count).filter(|i|(i-1)/(s.count/2)==team).all(|i|sim.gameplay.script.kingdoms[i].defeated);
        if lost(0)!=lost(1){
            let winner=if lost(0){2}else{1};
            let data=serde_json::to_vec(&(&m.objects,&sim.gameplay.script.kingdoms,sim.ticks))?;
            let packet=serde_json::json!({"Tick":s.tick+1,"Hash":blake3::hash(&data).to_hex().to_string(),"Winner":winner});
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

pub fn replaying()->bool{
 NET.lock().unwrap().as_ref().is_some_and(|s|s.tick<s.replay)
}
pub fn latency()->String{
 let lock=NET.lock().unwrap();
 let Some(s)=lock.as_ref() else{return String::new()};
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

pub fn ended()->bool{NET.lock().unwrap().as_ref().is_some_and(|s|matches!(s.failed.as_deref(),Some("Walkower"|"Mecz zakończony")))}
