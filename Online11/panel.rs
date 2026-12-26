use super::{Controls,Style,Action,r};
use std::sync::{LazyLock,Mutex,mpsc};
use serde_json::{Value,json};
use std::io::{BufRead,Write};
#[derive(Default)]
struct Panel {
 page:u8, field:usize, values:[String;5], session:String, nick:String,
 size:usize, civ:usize, team:usize, ranked:bool,
 rows:Vec<Value>, offset:usize, note:String,
 rx:Option<mpsc::Receiver<(String,Value)>>
}
static UI:LazyLock<Mutex<Panel>>=LazyLock::new(||Mutex::new(Panel::default()));
fn logout(u:&mut Panel){
 if !u.session.is_empty(){
  let req=json!({"Action":"logout","Nick":u.nick,"Session":u.session});
  std::thread::spawn(move||{if let Ok(mut c)=crate::online::bridge(){
    let _=c.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let _=writeln!(c,"{req}");
    let _=std::io::BufReader::new(c).read_line(&mut String::new());
  }});
 }
 *u=Panel::default();
}
pub fn clear(){logout(&mut UI.lock().unwrap());}
fn short(s:&str,n:usize)->String{s.chars().skip(s.chars().count().saturating_sub(n)).collect()}
pub(super) fn controls(c:&mut Controls,x:i32,y:i32){
 let u=UI.lock().unwrap();
 let mut add=|id:i16,col:i32,row:i32,label:String|{
    let field=(10..15).contains(&id);
    let w=c.add(r(x+54+col*200,y+74+row*29,if field{389}else{189},27),label,Action::RandomSize(id),if field{Style::Field}else{Style::Button("D_MSGWND/BTN")});
    if id>=40{w.enabled=false;}
    if field{w.checked=Some(u.field+10==id as usize);}
 };
 if !crate::online::busy()&&u.rx.is_none(){
 let mut input=|i:usize,row:i32,label:&str|{
    let v=if i==1{"*".repeat(u.values[i].chars().count())}else{u.values[i].clone()};
    add(10+i as i16,0,row,format!("{label}  {}",short(&v,26)));
 };
 match u.page{
  0=>{
   input(0,0,"Nick");input(1,1,"Hasło");
   add(20,0,2,"Zaloguj".into());add(21,1,2,"Załóż konto".into());
   add(22,0,3,"Nie pamiętam hasła".into());add(23,1,3,"Gra LAN".into());
  }
  1|2=>{
   input(0,0,"Nick");input(2,1,"E-mail");input(1,2,"Hasło (min. 15)");input(3,3,"Kod z poczty");
   add(24,0,4,"Wyślij kod".into());add(25,1,4,if u.page==1{"Zarejestruj"}else{"Zmień hasło"}.into());
  }
  3=>{
   if !u.ranked{input(4,2,"Kod pokoju");}else{add(40,0,2,"Limit 200 Elo".into());add(41,1,2,"Powrót do 60 s".into());}
   add(30,0,0,format!("{}v{}",u.size+1,u.size+1));add(31,1,0,if u.ranked{"Rankingowy"}else{"Zwykły"}.into());
   add(32,0,1,["Losowa nacja","Europa","Arabia","Azja","Słowianie"][u.civ].into());
   add(33,1,1,["Drużyna auto","Drużyna A","Drużyna B"][u.team].into());
   add(34,0,3,"Szukaj gry".into());add(35,1,3,"Wróć do meczu".into());
   add(36,0,4,"Ranking TOP 100".into());add(37,1,4,"Wyloguj".into());
  }
  4=>{add(38,0,4,"Poprzednia".into());add(39,1,4,"Następna".into());}
  _=>for n in 1..=4{add(n,(n as i32-1)%2,(n as i32-1)/2,format!("{n}v{n} LAN"))}
 }
 }
 c.add(r(x+155,y+258,189,27),if crate::online::busy(){"Anuluj"}else if u.page==0{"Zamknij"}else{"Wstecz"}.into(),Action::Back,Style::Button("D_MSGWND/BTN"));
}
pub(super) fn title()->String{
 match UI.lock().unwrap().page{
  0=>"Logowanie",1=>"Nowe konto",2=>"Odzyskaj konto",3=>"Gra online",4=>"Ranking TOP 100",_=>"Gra LAN"
 }.into()
}
pub(super) fn labels()->Vec<(i32,String)>{
 let u=UI.lock().unwrap();
 if crate::online::busy(){return vec![(125,"Oczekiwanie na graczy...".into())]}
 if u.rx.is_some(){return vec![(125,"Łączenie z serwerem...".into())]}
 let mut rows=vec![];
 if u.page==4{
   rows.push((75,"Poz.|Gracz|Elo|Wygrane|Porażki".into()));
   for (i,p) in u.rows.iter().enumerate().skip(u.offset).take(6){
     rows.push((91+16*(i-u.offset) as i32,format!("{}.|{}|{}|{}|{}",i+1,p["Nick"].as_str().unwrap_or("?"),p["Elo"],p["W"],p["L"])));
   }
   if u.rows.is_empty(){rows.push((130,"Brak rozegranych meczów".into()));}
 }
 rows.push((220,if !u.note.is_empty(){u.note.clone()}else if u.page==3{if u.ranked{format!("{}   -   Automatyczny dobór według Elo",u.nick)}else{format!("{}   -   Pusty kod = gra publiczna",u.nick)}}else if u.page==1{"Nick 3-16 znaków. Wpisz e-mail i wyślij kod.".into()}else if u.page==2{"Podaj nick, e-mail i nowe hasło.".into()}else if u.page==0{"Tab zmienia pole. Kliknij Zaloguj, aby wejść.".into()}else{String::new()}));
 rows
}
pub fn key(t:&str){
 let mut u=UI.lock().unwrap();
 if u.rx.is_some()||crate::online::busy()||u.page>=4{return}
 let i=u.field;
 if t=="\t"{u.field=match u.page{0=>1-i.min(1),1|2=>[2,3,1,0,0][i],_=>4};return}
 if i==4&&u.ranked{return}
 let s=&mut u.values[i];
 if t=="\u{8}"{s.pop();return}
 for ch in t.chars().filter(|ch|!ch.is_control()){
   if s.chars().count()>= [16,128,254,12,48][i]{break}
   s.push(ch);
 }
}
pub fn back()->bool{
 let mut u=UI.lock().unwrap();
 if crate::online::busy(){crate::online::cancel();return true}
 if u.page==0{*u=Panel::default();return false}
 if u.page==4{u.page=3;u.field=4;}else{logout(&mut u);}
 true
}
pub fn action(id:i16){
 let mut u=UI.lock().unwrap();
 if u.rx.is_some()||crate::online::busy(){return}
 u.note.clear();
 match id{
  1..=4=>{crate::online::join(id as usize);return}
  10..=14=>{u.field=(id-10)as usize;return}
  21|22|23=>{u.page=if id==21{1}else if id==22{2}else{5};u.field=0;u.values[1].clear();return}
  30=>{u.size=(u.size+1)%4;return}
  31=>{u.ranked=!u.ranked;u.team=0;u.values[4].clear();return}
  32=>{u.civ=(u.civ+1)%5;return}
  33=>{if !u.ranked{u.team=(u.team+1)%3}return}
  37=>{logout(&mut u);return}
  38=>{u.offset=u.offset.saturating_sub(6);return}
  39=>{if u.offset+6<u.rows.len(){u.offset+=6}return}
  _=>{}
 }
 let op=match id{20=>"login",24 if u.page==1=>"verify",24=>"forgot",25 if u.page==1=>"register",25=>"reset",34=>"join",35=>"back",36=>"board",_=>return};
 if id==34&&!u.values[4].is_empty()&&u.values[4].len()<12{u.note="Kod pokoju musi mieć min. 12 znaków".into();return}
 if matches!(id,20|25)&&u.values[1].chars().count()<15{u.note="Hasło musi mieć min. 15 znaków".into();return}
 let mut req=json!({"Action":op,"Nick":u.values[0],"Session":u.session});
 if matches!(id,24|25){req["Email"]=json!(u.values[2]);}
 if matches!(id,20|25){req["Password"]=json!(u.values[1]);u.values[1].clear();}
 if id==25{req["Code"]=json!(u.values[3]);u.values[3].clear();}
 if matches!(id,34|35){
   req["Mode"]=json!(if u.ranked{"ranked"}else{"normal"});
   req["Size"]=json!(u.size+1);req["Team"]=json!(u.team);req["Civ"]=json!(u.civ);req["Room"]=json!(u.values[4]);
   crate::online::enter(u.size+1,req);return
 }
 let (tx,rx)=mpsc::channel();u.rx=Some(rx);
 std::thread::spawn(move||{
   let response=(||->crate::Result<Value>{
    let mut c=crate::online::bridge()?;
    c.set_read_timeout(Some(std::time::Duration::from_secs(20)))?;
    writeln!(c,"{req}")?;
    let mut line=String::new();
    std::io::BufReader::new(c).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
   })().unwrap_or(Value::Null);
   let _=tx.send((op.into(),response));
 });
}
pub fn refresh()->bool{
 let mut u=UI.lock().unwrap();
 let Some((op,data))=u.rx.as_ref().and_then(|rx|rx.try_recv().ok())else{return false};
 u.rx=None;
 if data.is_null(){u.note="Brak połączenia TLS z serwerem".into();}
 else if data[0]==-3{u.note="Sprawdź dane, kod lub limit prób".into();}
 else if op=="login"&&data["Session"].is_string(){
  u.session=data["Session"].as_str().unwrap().into();u.nick=u.values[0].clone();u.page=3;u.field=4;
 }else if op=="board"&&data.is_array(){u.rows=data.as_array().unwrap().clone();u.offset=0;u.page=4;}
 else if op=="verify"||op=="forgot"{u.note="Sprawdź pocztę. Kod ważny 10 minut".into();u.field=3;}
 else if op=="register"||op=="reset"{u.page=0;u.field=1;u.values[2].clear();u.note="Gotowe. Zaloguj się".into();}
 else{u.note="Nieprawidłowa odpowiedź".into();}
 true
}
