use std::{io::{Read,Write},net::TcpStream,sync::{Mutex,mpsc},time::Duration};
use crate::{gameplay::{self,Request,Catalog},simulation::Simulation,world::{MissionWorld,GameSetup,KingdomChoice,ObjectLibrary},map::MapGrid};
type Start=(u64,usize,u8);
struct Session {
    rx:mpsc::Receiver<Result<TcpStream,String>>,socket:Option<TcpStream>,buf:Vec<u8>,out:Vec<u8>,
    slot:u8,count:usize,tick:u64,sent:bool,pending:Vec<Request>,failed:Option<String>
}
static NET:Mutex<Option<Session>>=Mutex::new(None);
pub fn cancel(){*NET.lock().unwrap()=None;}
pub fn busy()->bool{NET.lock().unwrap().is_some()}
pub fn slot()->u8{NET.lock().unwrap().as_ref().map_or(0,|s|s.slot)}
pub fn join(size:usize){
    let (tx,rx)=mpsc::channel();
    *NET.lock().unwrap()=Some(Session{rx,socket:None,slot:0,count:size*2,buf:vec![],out:format!("[\"OT176-02\",{}]\n",size).into_bytes(),tick:0,sent:false,pending:vec![],failed:None});
    std::thread::spawn(move||{
        let result=(||->crate::Result<TcpStream>{
            let host=std::env::var("OT_SERVER").unwrap_or_else(|_|"127.0.0.1".into());
            let addr=std::net::SocketAddr::new(host.parse()?,18761);
            if !(addr.ip().is_loopback()||matches!(addr.ip(),std::net::IpAddr::V4(v) if v.is_private())){return Err("Tylko LAN".into())}
            let stream=TcpStream::connect_timeout(&addr,Duration::from_secs(5))?;
            stream.set_nodelay(true)?;
            stream.set_nonblocking(true)?;
            Ok(stream)
        })();
        let _=tx.send(result.map_err(|_|"Brak połączenia z serwerem LAN".to_owned()));
    });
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
        if let Some(i)=self.buf.iter().position(|&b|b==10){return Ok(Some(self.buf.drain(..=i).collect()))}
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
    let start:Start=serde_json::from_slice(&line)?;
    if start.1!=s.count || !(1..=s.count as u8).contains(&start.2){return Err("Zła konfiguracja".into())}
    s.slot=start.2;
    Ok(Some(start))
}
pub fn setup(n:usize)->GameSetup{
 GameSetup{players:Some(n),human:Some(0),kingdoms:(0..n).map(|record|KingdomChoice{
    record,color:record as u8+1,team:1+(record>=n/2) as u8,name:Some(format!("Gracz {}",record+1)),..Default::default()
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
    s.pending.extend(requests.into_iter().filter(|r|r.cheat.is_none()&&r.order!="cheat").take(64-s.pending.len()));
    if !s.sent{
        let mut h=blake3::Hasher::new();
        if s.tick%20==0 {
            for o in &m.objects{h.update(&[o.owner]);for v in [o.id,o.x,o.y,o.health,o.class as u16]{h.update(&v.to_le_bytes());}}
            for k in &m.kingdoms{for r in k.resources{h.update(&r.to_le_bytes());}}
        }
        s.out=serde_json::to_vec(&(s.tick,h.finalize().to_hex().to_string(),&s.pending))?;
        s.out.push(10);s.pending.clear();s.sent=true;
    }
    let Some(line)=s.line()? else{return Ok(false)};
    let (tick,batch):(i64,Vec<(u8,Request)>)=serde_json::from_slice(&line)?;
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
    sim.speed=10;
    gameplay::advance(sim,m,g,lib,c,Duration::from_millis(50),10,true);
    // The common simulation steps from seat 1. The end screen is local.
    if s.count==2 && let Some((_,at))=sim.gameplay.script.over {
        let standing=&sim.gameplay.script.kingdoms;
        if standing[1].defeated!=standing[2].defeated {
            sim.gameplay.script.over=Some((!standing[s.slot as usize].defeated,at));
        }
    }
    viewpoint(m,s.slot);
    s.sent=false;s.tick+=1;Ok(true)
 })();
 if let Err(e)=&result{s.failed=Some(e.to_string());s.socket=None}
 result
}
