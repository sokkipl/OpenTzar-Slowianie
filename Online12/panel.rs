use super::{Controls,Style,Action,r};
use std::sync::{LazyLock,Mutex,mpsc};
use serde_json::{Value,json};
use std::io::{BufRead,Write};
#[derive(Default)]
struct Panel {
 tv:usize, tv_target:String, room:Value,side:usize,ping:u64,poll:Option<std::time::Instant>,started:Option<std::time::Instant>,
 post_solo:bool,origin:u8,local:Vec<Value>,record:usize,index:usize,kind:usize,choice:i16,pending:bool,reports:bool,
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
    if matches!(id,40|41){w.enabled=false;}
    if field{w.checked=Some(u.field+10==id as usize);}
 };
 if !crate::online::busy()&&u.rx.is_none(){
 let mut input=|i:usize,row:i32,label:&str|{
    let v=if i==1||i==4&&matches!(u.page,3|20|26){"*".repeat(u.values[i].chars().count())}else{u.values[i].clone()};
    add(10+i as i16,0,row,format!("{label}  {}",short(&v,26)));
 };
 match u.page{
  0=>{
   input(0,0,"Nick");input(1,1,"Hasło");
   add(20,0,2,"Zaloguj".into());add(21,1,2,"Załóż konto".into());
   add(22,0,3,"Nie pamiętam hasła".into());if !u.pending{add(55,1,3,"Single Player".into());}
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
   add(91,0,5,"Pokoje".into());add(111,1,5,"TV Tzar".into());
   add(36,0,4,"Ranking TOP 100".into());add(50,1,4,"Kronika chwały".into());
  }
  6=>{
   for (row,a,b,left,right) in [(0,51,52,"Sława graczy","Mój profil"),(1,53,54,"Oceń graczy","Moje kary"),(2,57,55,"Tytuły","Single Player"),(3,36,37,"Ranking Elo","Wyloguj")]{
    add(a,0,row,left.into());add(b,1,row,right.into());
   }
   add(111,0,5,"TV Tzar".into());if u.origin==0||u.origin==2&&!u.session.is_empty(){add(56,0,4,"Graj online".into());}add(92,1,4,"Historia bitew".into());
  }
  7=>{
   add(59,0,1,"Poprzedni".into());add(58,1,1,"Następny".into());
   if !u.rows.is_empty(){
    for i in 0..4{add((if u.reports{64}else{60})+i as i16,(i%2) as i32,2+(i/2)as i32,if u.reports{REPORTS[i]}else{AWARDS[i]}.into());}
    add(85,0,4,if u.reports{"Pochwały"}else{"Zgłoś gracza"}.into());
   }
  }
  9=>{add(93,0,5,"Statystyki".into());add(94,1,5,"Kontakty".into());add(57,0,4,"Tytuły".into());add(54,1,4,"Moje kary".into());}
  10=>{
   add(82,0,2,"Poprzedni".into());add(71,1,2,"Następny".into());
   add(70,0,3,"Wyślij wynik".into());add(74,1,3,"Rekordy mapy".into());
   add(55,0,4,"Single Player".into());
  }
  11=>{
   add(72,0,0,"Moje zwycięstwa".into());add(73,1,0,"Ranking ogólny".into());
   for i in 0..4{add(76+i as i16,(i%2)as i32,1+(i/2)as i32,KINDS[i].into());}
   if !u.session.is_empty(){add(81,0,3,"Moje zgłoszenia".into());}
  }
  13|17|18=>{
    add(59,0,3,"Poprzedni".into());add(58,1,3,"Następny".into());
    if !u.rows.is_empty(){if u.page==13{add(75,0,4,"Odwołaj się".into());}else{add(80,0,4,"Tabela wyników".into());}}
  }
  16=>{add(68,0,3,"Potwierdź".into());add(69,1,3,"Anuluj".into());}
  15=>{add(84,0,4,"Poprzednia".into());add(83,1,4,"Następna".into());}
  4|8|12|14=>{
   add(38,0,4,"Poprzednia".into());add(39,1,4,"Następna".into());
   if matches!(u.page,4|8)&&!u.rows.is_empty(){add(86,0,5,"Profile graczy".into());}
  }
  20=>{
   input(4,2,"Hasło");
   add(59,0,3,"Poprzedni".into());add(58,1,3,"Następny".into());
   add(95,0,4,"Utwórz pokój".into());add(96,1,4,"Dołącz".into());
   add(97,0,5,format!("Mapa {} × {}",side15(&u),side15(&u)));add(91,1,5,"Odśwież".into());
  }
  21=>{
   add(98,0,4,"Gotowość".into());add(99,1,4,"Czat i zaproszenia".into());
   add(100,0,5,"Zmień nację".into());add(101,1,5,"Drużyna / kolor".into());
  }
  22=>{
   input(4,3,"Tekst lub nick");
   let tv=u.room["TV"].as_i64().unwrap_or(-1);
   if u.room["Host"].as_str().is_some_and(|x|x.eq_ignore_ascii_case(&u.nick)){
    add(117,0,2,if tv<0{"TV wyłączona".into()}else{format!("{} · {} min",if u.room["Cup"]==true{"Turniej"}else{"TV"},tv/60)});
   }
   add(102,0,4,"Wyślij".into());add(103,1,4,"Zaproś".into());
   add(104,0,5,"Zmień drużynę".into());add(105,1,5,"Zmień kolor".into());
  }
  23=>{
   add(59,0,3,"Poprzednia".into());add(58,1,3,"Następna".into());
   if !u.rows.is_empty(){add(106,0,4,"Obejrzyj".into());add(107,1,4,"Zaproś na rewanż".into());}
  }
  24=>{add(108,0,4,"Zmień portret".into());add(94,1,4,"Kontakty".into());}
  25=>{
   input(4,2,"Nick");
   add(59,0,3,"Poprzedni".into());add(58,1,3,"Następny".into());
   add(109,0,4,"Dodaj / usuń".into());add(110,1,4,"Ignoruj / odblokuj".into());
  }
  26=>{
   input(4,3,"Kod prywatny");
   add(112,0,4,TV21[u.tv].into());add(113,1,4,"Odśwież".into());
   add(59,0,5,"Poprzedni".into());add(58,1,5,"Następny".into());
   if !u.rows.is_empty(){add(114,1,2,"Obserwuj".into());}
   add(115,0,2,"Sterowanie TV".into());
  }
  27=>{}
  19=>{
   add(116,0,5,"Obserwuj w TV".into());
   add(59,0,4,"Poprzedni".into());add(58,1,4,"Następny".into());
  }
  _=>for n in 1..=4{add(n,(n as i32-1)%2,(n as i32-1)/2,format!("{n}v{n} LAN"))}
 }
 }
 c.add(r(x+155,y+258,189,27),if crate::online::busy(){"Anuluj"}else if u.page==10&&u.post_solo{"Pomiń"}else if u.page==0&&!u.pending{"Zamknij"}else{"Wstecz"}.into(),Action::Back,Style::Button("D_MSGWND/BTN"));
}
pub(super) fn title()->String{
 match UI.lock().unwrap().page{
  0=>"Logowanie",1=>"Nowe konto",2=>"Odzyskaj konto",3=>"Gra online",4=>"Ranking TOP 100",6=>"Kronika chwały",7=>"Oceń uczestnika",8=>"Sława graczy",9=>"Mój profil",10=>"Wynik bitwy",11=>"Single Player",12=>"Ranking singla",13=>"Decyzje i odwołania",14=>"Rekordy mapy",15=>"Tytuły",16=>"Potwierdzenie",17=>"Wybierz mapę",18=>"Moje zgłoszenia",19=>"Profil gracza",20=>"Pokoje",21=>"Gotowość do bitwy",22=>"Czat i ustawienia",23=>"Ostatnie bitwy",24=>"Statystyki",25=>"Znajomi i ignorowani",26=>"TV Tzar",27=>"Sterowanie TV",_=>"Gra LAN"
 }.into()
}
pub(super) fn labels()->Vec<(i32,String)>{
 let u=UI.lock().unwrap();
 if crate::online::busy(){if let Some(sec)=crate::online::wait21(){return vec![(125,format!("TV Tzar • start za {}:{:02}",sec/60,sec%60))]}let pos=crate::online::position20();return vec![(125,if pos==0{"Oczekiwanie na graczy...".into()}else{format!("Kolejka meczów – miejsce {pos}")})]}
 if u.rx.is_some(){return vec![(125,"Łączenie z serwerem...".into())]}
 let mut rows=vec![];
 if u.page==4{
   rows.push((75,"Poz.|Gracz|Elo|Wygrane|Porażki".into()));
   for (i,p) in u.rows.iter().enumerate().skip(u.offset).take(6){
     rows.push((91+16*(i-u.offset) as i32,format!("{}.|{}|{}|{}|{}",i+1,p["Nick"].as_str().unwrap_or("?"),p["Elo"],p["W"],p["L"])));
   }
   if u.rows.is_empty(){rows.push((130,"Brak rozegranych meczów".into()));}
 }
 detail(&u,&mut rows);
 rows.push((if matches!(u.page,3|9|20|21|22|26|19|6){243}else{220},if matches!(u.page,3|9|20|21|22|26|19|6)&&!u.note.is_empty(){u.note.clone()}else if matches!(u.page,3|9|20|21|22|26|19|6)||matches!(u.page,4|8)&&!u.rows.is_empty(){String::new()}else if !u.note.is_empty(){u.note.clone()}else if u.page==3{if u.ranked{format!("{}   -   Automatyczny dobór według Elo",u.nick)}else{format!("{}   -   Pusty kod = gra publiczna",u.nick)}}else if u.page==1{"Nick 3-16 znaków. Wpisz e-mail i wyślij kod.".into()}else if u.page==2{"Podaj nick, e-mail i nowe hasło.".into()}else if u.page==0{"Tab zmienia pole. Kliknij Zaloguj, aby wejść.".into()}else{String::new()}));
 rows
}
pub fn key(t:&str){
 let mut u=UI.lock().unwrap();
 if u.rx.is_some()||crate::online::busy()||(u.page>=4&&!matches!(u.page,20|22|25|26)){return}
 let i=u.field;
 if t=="\t"{u.field=match u.page{0=>1-i.min(1),1|2=>[2,3,1,0,0][i],_=>4};return}
 if i==4&&u.ranked&&u.page==3{return}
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
 u.note.clear();u.rx=None;
 let dest=match u.page{
  27=>26,
  26=>{u.values[4].clear();if u.origin==0{3}else{6}},
  20=>{u.values[4].clear();3},
  21=>{let id=u.room["ID"].clone();send(&mut u,"leave",json!({"Match":id}));u.room=Value::Null;u.values[4].clear();3},
  22=>{u.values[4].clear();21},
  23=>if u.origin==0{3}else{6},
  24|25=>6,
  0 if u.pending=>{u.pending=false;10},
  0=>return false,
  1|2=>{u.values=Default::default();u.field=0;0},
  4 if u.origin==0=>3,
  4|7|8|9|13|15=>6,
  6 if u.origin==0=>3,
  16=>7,
  19=>u.choice as u8,
  12|14|17|18=>11,
  10 if !u.post_solo=>11,
  11 if u.origin==1=>return false,
  11 if u.origin==2&&!u.local.is_empty()&&u.post_solo=>10,
  11 if u.session.is_empty()=>0,
  11=>6,
  _=>return false
 };
 u.page=dest;if dest==3{u.field=4;}
 true
}
pub fn action(id:i16){
 let mut u=UI.lock().unwrap();
 if u.rx.is_some()||crate::online::busy(){return}
 u.note.clear();
 if special(&mut u,id){return}
 match id{
  1..=4=>return,
  10..=14=>{u.field=(id-10)as usize;return}
  21|22=>{u.page=if id==21{1}else if id==22{2}else{5};u.field=0;u.values[1].clear();return}
  30=>{u.size=(u.size+1)%4;return}
  31=>{u.ranked=!u.ranked;u.team=0;u.values[4].clear();return}
  32=>{u.civ=(u.civ+1)%5;return}
  33=>{if !u.ranked{u.team=(u.team+1)%3}return}
  37=>{let origin=u.origin;let local=std::mem::take(&mut u.local);logout(&mut u);u.local=local;u.origin=origin;return}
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
    c.set_read_timeout(Some(std::time::Duration::from_secs(90)))?;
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
 if u.rx.is_none()&&matches!(u.page,21|22)&&!crate::online::busy()&&u.poll.is_none_or(|t|t.elapsed().as_millis()>2500){
    let req=json!({"Match":u.room["ID"],"Ping":u.ping});
    send(&mut u,"poll",req);
 }
 let Some((op,data))=u.rx.as_ref().and_then(|rx|rx.try_recv().ok())else{return false};
 u.rx=None;
 if let Some(t)=u.started.take(){u.ping=t.elapsed().as_millis() as u64;}
 u.poll=Some(std::time::Instant::now());
 if data.is_null(){u.note="Brak połączenia TLS z serwerem".into();}
 else if data[0]==-3{
  if op=="submit"{u.session.clear();u.page=0;u.pending=true;u.field=0;}
  u.note="Sprawdź dane, kod lub limit prób".into();
 }
 else if op=="login"&&data["Session"].is_string(){
  u.session=data["Session"].as_str().unwrap().into();u.nick=u.values[0].clone();if u.pending{u.page=10;submit(&mut u);}else{u.page=3;u.field=4;}
 }else if op=="board"&&data.is_array(){u.rows=data.as_array().unwrap().clone();u.offset=0;u.page=4;}
 else if op=="verify"||op=="forgot"{u.note="Sprawdź pocztę. Kod ważny 10 minut".into();u.field=3;}
 else if op=="register"||op=="reset"{u.page=0;u.field=1;u.values[2].clear();u.note="Gotowe. Zaloguj się".into();}
 else{reply(&mut u,&op,&data);}
 true
}
fn text<'a>(x:&'a Value,k:&str)->&'a str{x[k].as_str().unwrap_or("")}
fn pick(u:&Panel)->Value{u.rows.get(u.index).cloned().unwrap_or_default()}
fn clean(s:&str)->String{s.chars().filter(|c|!c.is_control()&&*c!='|').take(36).collect()}
fn time(v:&Value)->String{let s=v["Ticks"].as_u64().unwrap_or(0)/20;format!("{}:{:02}",s/60,s%60)}
fn brief(v:&Value)->String{
 format!("{} · {} · {}{}",clean(text(v,"Title")).chars().take(17).collect::<String>(),["Łatwy","Normalny","Trudny"].get(v["Difficulty"].as_u64().unwrap_or(0) as usize).unwrap_or(&"?"),time(v),if v["Loaded"]==true{" · zapis"}else{""})
}
fn send(u:&mut Panel,op:&'static str,mut req:Value){
 u.started=Some(std::time::Instant::now());req["Action"]=json!(op);req["Nick"]=json!(u.nick);req["Session"]=json!(u.session);
 let (tx,rx)=mpsc::channel();u.rx=Some(rx);
 std::thread::spawn(move||{
   let response=(||->crate::Result<Value>{
    let mut c=crate::online::bridge()?;
    c.set_read_timeout(Some(std::time::Duration::from_secs(30)))?;
    writeln!(c,"{req}")?;
    let mut line=String::new();
    std::io::BufReader::new(c).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
   })().unwrap_or(Value::Null);
   let _=tx.send((op.into(),response));
 });
}
fn archive(root:&std::path::Path)->Vec<Value>{
 std::fs::read(root.join("solo12.json")).ok().and_then(|b|serde_json::from_slice::<Vec<Value>>(&b).ok()).unwrap_or_default()
}
pub fn solo(root:&std::path::Path,result:Option<Value>){
 let mut u=UI.lock().unwrap();
 logout(&mut u);
 u.local=archive(root);
 u.post_solo=result.is_some();u.origin=if result.is_some(){2}else{1};
 if let Some(v)=result{
  if !u.local.contains(&v){
   u.local.insert(0,v);u.local.truncate(100);
   let _=std::fs::create_dir_all(root);
   if std::fs::write(root.join("solo12.json"),u.local_as_bytes()).is_err(){u.note="Nie udało się zapisać historii".into();}
  }
  u.page=10;
 }else{u.page=11;}
}
impl Panel{
 fn local_as_bytes(&self)->Vec<u8>{serde_json::to_vec(&self.local).unwrap_or_default()}
}
pub fn after_match(root:&std::path::Path){
 let pending=crate::online::pending25();
 crate::online::cancel();
 let mut u=UI.lock().unwrap();u.origin=2;u.page=6;u.local=archive(root);u.record=0;u.note=if pending{"Wynik w trakcie weryfikacji. Możesz grać dalej."}else{"Bitwa zakończona. Możesz ocenić graczy."}.into();
}
pub fn origin()->u8{UI.lock().unwrap().origin}
fn submit(u:&mut Panel){
 let Some(v)=u.local.get(u.record).cloned()else{u.note="Brak wyniku".into();return};
 if v["Cheats"]==true{u.note="Kody wykluczają wynik z rankingu".into();return}
 if u.session.is_empty(){
  u.pending=true;u.page=0;u.field=0;u.note="Zaloguj się, aby wysłać wynik".into();
 }else{
  u.pending=false;
  send(u,"submit",json!({"Run":v}));
 }
}
const KINDS:[&str;4]=["Kampanie","Gotowe mapy","Przejęcie flagi","Oblężenie"];
const AWARDS:[&str;4]=["Wierny sojusznik","Wybitny strateg","Godny przeciwnik","Urodzony dowódca"];
const REPORTS:[&str;4]=["Porzucenie bitwy","Nadużycie zasobów","Sabotaż sojuszu","Oszustwo"];
const TV21:[&str;6]=["Na żywo","TOP 100","Popularne powtórki","Znajomi","Turnieje","Powtórka tygodnia"];
fn special(u:&mut Panel,id:i16)->bool{
 let v=pick(u);
 match id{
  111|112|113|116=>{
    if id==111||id==116{u.tv=0;u.tv_target=if id==116{text(&v,"Nick").into()}else{String::new()};u.field=4;u.values[4].clear();}
    if id==112{u.tv=(u.tv+1)%6;u.tv_target.clear();}
    let req=json!({"Kind":u.tv,"Room":u.values[4],"Target":u.tv_target});
    send(u,"tv21",req);
  }
  114=>if !v.is_null(){
   crate::online::enter(v["Size"].as_u64().unwrap_or(1) as usize,json!({"Action":if v["Live"]==true{"spectate"}else{"watch"},"Nick":u.nick,"Session":u.session,"Room":u.values[4],"Match":v["Match"]}));
  },
  115=>u.page=27,
  117=>{let req=json!({"Match":u.room["ID"],"Kind":3});send(u,"change",req);}
  91=>{u.values[4].clear();u.field=4;send(u,"rooms",json!({}));}
  92=>send(u,"history",json!({})),
  93=>send(u,"stats",json!({})),
  94=>{u.values[4].clear();u.field=4;send(u,"contacts",json!({}));}
  95|96|107=>{
   let mut req=json!({"Size":u.size+1,"Civ":u.civ,"Side":side15(u),"Room":u.values[4],"Match":v["ID"]});
   if id==95{req["Match"]=json!("");}if id==107{req=json!({"Size":v["Size"],"Civ":v["Civ"],"Side":v["Side"],"Match":v["Match"]});}
   send(u,if id==96{"enter"}else{"create"},req);
  }
  97=>u.side=(u.side+1)%3,
  99|101=>{u.page=22;u.field=4;u.values[4].clear();}
  98|100|102..=105=>{
    let op=match id{98=>"ready",102=>"chat",103=>"invite",_=>"change"};
    let req=json!({"Match":u.room["ID"],"Kind":match id{104=>1,105=>2,_=>0},"Target":u.values[4],"Ping":u.ping});
    u.values[4].clear();send(u,op,req);
  }
  106=>if v["Replay"]==true{
    crate::online::enter(v["Size"].as_u64().unwrap_or(1) as usize,json!({"Action":"watch","Nick":u.nick,"Session":u.session,"Match":v["Match"]}));
  }else{u.note="Brak nagrania lub minęło 7 dni".into();},
  108=>send(u,"portrait",json!({})),
  109|110=>{
    let target=if u.values[4].is_empty(){text(&v,"Nick")}else{&u.values[4]}.to_owned();
    u.values[4].clear();send(u,if id==109{"friend"}else{"ignore"},json!({"Target":target}));
  }
  86=>{u.choice=u.page as i16;u.index=u.offset;u.page=19;}
  85=>u.reports=!u.reports,
  50=>{u.page=6;u.note.clear();}
  51=>send(u,"glory",json!({})),
  52=>send(u,"profile",json!({})),
  53=>send(u,"recent",json!({})),
  54=>send(u,"cases",json!({})),
  55=>{u.page=11;}
  56=>{u.origin=0;u.page=3;u.field=4;}
  57=>{u.page=15;u.offset=0;}
  58=>{if !u.rows.is_empty(){u.index=(u.index+1)%u.rows.len()}}
  59=>{if !u.rows.is_empty(){u.index=(u.index+u.rows.len()-1)%u.rows.len()}}
  60..=67=>{
   if v.is_null(){u.note="Brak gracza".into();return true}
   u.choice=id;u.page=16;
  }
  68=>{let choice=u.choice;
   let req=json!({"Match":v["Match"],"Target":v["Nick"],"Kind":(choice-60)%4});
   u.page=7;send(u,if choice<64{"praise"}else{"report"},req);
  }
  69=>u.page=7,
  70=>submit(u),
  71=>{u.page=10;if !u.local.is_empty(){u.record=(u.record+1)%u.local.len()}}
  72=>{if u.local.is_empty(){u.note="Brak lokalnych zwycięstw".into()}else{u.page=10}}
  73=>send(u,"overall",json!({})),
  74=>{if let Some(run)=u.local.get(u.record).cloned(){send(u,"records",json!({"Run":run}));}}
  75=>send(u,"appeal",json!({"Match":v["Match"]})),
  76..=79=>{u.kind=(id-76)as usize;if id>=78{u.note="Tryb w przygotowaniu".into()}else{let k=u.kind;send(u,"catalog",json!({"Kind":k}));}}
  80=>{if !v.is_null(){send(u,"records",json!({"Run":v}));}}
  81=>send(u,"mine",json!({})),
  82=>{if !u.local.is_empty(){u.record=(u.record+u.local.len()-1)%u.local.len()}}
  83=>{u.offset=(u.offset+6)%30;}
  84=>{u.offset=(u.offset+24)%30;}
  _=>return false
 }
 true
}
fn side15(u:&Panel)->usize{[128,192,256][u.side%3]}
fn reply(u:&mut Panel,op:&str,data:&Value){
 if matches!(op,"friend"|"ignore"|"portrait")&&data["Message"]=="Zapisano"{
   send(u,if op=="portrait"{"stats"}else{"contacts"},json!({}));return
 }
 if data["ID"].is_string(){
  u.room=data.clone();
  if u.page!=22{u.page=21;}
  if data["Start"]==true{
   let n=data["Size"].as_u64().unwrap_or(1) as usize;
   crate::online::enter(n,json!({"Action":"join","Nick":u.nick,"Session":u.session,"Size":n,"Match":data["ID"],"Mode":"normal"}));
   u.page=3;
  }
  return
 }
 if op=="poll"&&data["Message"]=="Pokój wygasł"{u.page=3;}

 if let Some(note)=data["Message"].as_str(){u.note=note.into();return}
 u.page=match op{"tv21"=>26,"rooms"=>20,"history"=>23,"stats"=>24,"contacts"=>25,"glory"=>8,"recent"=>7,"profile"=>9,"cases"=>13,"overall"=>12,"records"=>14,"catalog"=>17,"mine"=>18,_=>return};
 u.rows=data.as_array().cloned().unwrap_or_default();u.index=0;u.offset=0;
 if u.rows.is_empty(){u.note="Brak wpisów".into();}
}
fn titles(i:usize)->(&'static str,usize){
 (TITLES[i],if i<10{i*50}else if i<20{500+(i-10)*100}else{1500+(i-20)*200})
}
fn detail(u:&Panel,rows:&mut Vec<(i32,String)>){
 let v=pick(u);
 match u.page{
  20=>{
    rows.push((75,format!("Nowy pokój {}v{} • hasło opcjonalne",u.size+1,u.size+1)));
    if !v.is_null(){rows.push((97,format!("{} · {}v{} · {} / {} · {} · {}",text(&v,"Host"),v["Size"],v["Size"],v["Players"].as_array().map_or(0,Vec::len),v["Size"].as_u64().unwrap_or(0)*2,v["Side"],if v["Private"]==true{"Hasło"}else{"Otwarty"})));}
  }
  21=>{
   let tv=u.room["TV"].as_i64().unwrap_or(-1);
   rows.push((58,if tv<0{"TV wyłączona".into()}else{format!("{} • opóźnienie {} min",if u.room["Cup"]==true{"Turniej"}else{"TV"},tv/60)}));
   if let Some(list)=u.room["Players"].as_array(){
    for (i,p) in list.iter().enumerate(){
     rows.push((73+i as i32*14,format!("{} · {} · {} · {} · K{} · {} ms",if p["Ready"]==true{"OK"}else{"–"},text(p,"Nick"),nation(p),["Auto","A","B"][p["Team"].as_u64().unwrap_or(0).min(2) as usize],p["Color"],p["Ping"])));
    }
   }
  }
  26=>{
   if !v.is_null(){
    let sec=v["Steps"].as_u64().unwrap_or(0)/20;
    let delay=v["Delay"].as_u64().unwrap_or(0)/60;
    let mode=if v["Tournament"]==true{"Turniej"}else if v["Ranked"]==true{"Ranking"}else{"Zwykły"};
    let n=v["Size"].as_u64().unwrap_or(1) as usize;
    let status=if v["Live"]==true{format!("TV -{delay} min • {} widz.",v["Viewers"])}else{format!("Powtórka • {} widz.",v["Views"])};
    rows.push((72,format!("{}/{}  {mode} {n}v{n}  {}:{:02}  {status}",u.index+1,u.rows.len(),sec/60,sec%60)));
    if let Some(players)=v["Players"].as_array(){for (i,team) in players.chunks(n).enumerate(){rows.push((90+i as i32*16,team.iter().map(|x|x.as_str().unwrap_or("").chars().take(10).collect::<String>()).collect::<Vec<_>>().join(" • ")));}}
   }else{rows.push((91,"Brak dostępnych transmisji w tej kategorii".into()));}
  }
  27=>for (i,t) in ["F6 • następny gracz     F7 • mgła wojny","F8 • statystyki / badania     F9 • cofnij 30 s","F10 • przyspiesz / wróć do 1×","Enter • czat widzów podczas transmisji","Kamera • jak w grze     Esc • menu","Rankingi • minimum 5 min opóźnienia","Kod pokoju + Odśwież • prywatna TV","Filtr zmienisz przyciskiem nad Poprzedni"].iter().enumerate(){rows.push((76+17*i as i32,(*t).into()));},
  22=>if let Some(lines)=u.room["Chat"].as_array(){for (i,line) in lines.iter().rev().take(3).rev().enumerate(){rows.push((74+i as i32*16,clean(line.as_str().unwrap_or(""))));}},
  23 if !v.is_null()=>{
    rows.push((75,format!("{} / {} · {} · {}v{} · {}",u.index+1,u.rows.len(),if v["Ranked"]==true{"Ranking"}else{"Zwykły"},v["Size"],v["Size"],if v["Won"]==true{"Wygrana"}else{"Porażka"})));
    rows.push((96,format!("{} · mapa {} · {} s",nation(&v),v["Side"],v["Steps"].as_u64().unwrap_or(0)/20)));
    if let Some(p)=v["Players"].as_array(){for (i,team) in p.chunks(p.len().max(2)/2).enumerate(){rows.push((117+i as i32*16,team.iter().map(|x|x.as_str().unwrap_or("").chars().take(10).collect::<String>()).collect::<Vec<_>>().join(" • ")));}}
  }
  24 if !v.is_null()=>{
    rows.push((75,format!("{} · {}% zwycięstw · seria {}",text(&v,"Medal"),v["Rate"],v["Streak"])));
    rows.push((94,format!("{} / {} wygranych · ulubiona nacja {}",v["Wins"],v["Games"],NATIONS[v["Favorite"].as_u64().unwrap_or(0).min(4) as usize])));
    for i in 1..5{rows.push((113+i as i32*14,format!("{}   {} / {}",NATIONS[i],v["Won"][i],v["Played"][i])));}
  }
  25 if !v.is_null()=>rows.push((90,format!("{} / {} · {} · {}",u.index+1,u.rows.len(),text(&v,"Nick"),if v["Blocked"]==true{"Ignorowany"}else{"Znajomy"}))),
  7 if !v.is_null()=>rows.push((74,format!("{} · {} · {} min temu · {}/{}",text(&v,"Nick"),if v["Ally"]==true{"Sojusznik"}else{"Rywal"},v["Minutes"].as_u64().unwrap_or(0),u.index+1,u.rows.len()))),
  8|12|14|15=>{
   let heading=match u.page{8=>"Poz.   Gracz   •   Tytuł   •   Chwała",12=>"Single Player   •   Punkty za misje",14=>"Gracz   •   Czas   •   Wynik",_=>"Poziom   •   Tytuł   •   Próg"};
   rows.push((74,heading.into()));
   for i in u.offset..u.offset+6{
    let line=if u.page==15{
     let (name,threshold)=titles(i);format!("{}.   {name}   ·   {threshold} PCh",i+1)
    }else if let Some(p)=u.rows.get(i){
      let tail=match u.page{8=>format!("{}   ·   {} PCh",text(p,"Title"),p["Points"]),12=>format!("{} pkt",p["Points"]),_=>format!("{}   ·   {} pkt",time(p),p["Score"])};
      format!("{}.  {}   ·   {}",i+1,text(p,"Nick"),tail)
    }else{continue};
    rows.push((91+16*(i-u.offset)as i32,line));
   }
  }
  19 if !v.is_null()=>{
   rows.push((78,format!("{} · {} · {} PCh",text(&v,"Nick"),text(&v,"Title"),v["Points"])));
   for i in 0..4{rows.push((105+i as i32*18,format!("{}   {}",AWARDS[i],v["Counts"][i])));}
  }
  9 if !v.is_null()=>{
   rows.push((78,format!("{}   ·   {}   ·   {} PCh",u.nick,text(&v,"Title"),v["Points"])));
   rows.push((98,format!("Elo {}   W {}   P {}   Single {}",v["Elo"],v["W"],v["L"],v["Solo"])));
   for i in 0..4{rows.push((119+i as i32*17,format!("{}   {}",AWARDS[i],v["Counts"][i])));}
  }
  10=>if let Some(run)=u.local.get(u.record){
    rows.push((74,if run["Cheats"]==true{"Wynik lokalny • użyto kodów"}else{"Zwycięstwo w grze pojedynczej"}.into()));
    rows.push((94,brief(run)));rows.push((112,format!("{} pkt   ·   {} / {}",run["Score"],u.record+1,u.local.len())));
  }
  13 if !v.is_null()=>{
   rows.push((76,format!("Decyzja {} / {}   ·   {}",u.index+1,u.rows.len(),text(&v,"Status"))));
   rows.push((98,format!("{}   ·   {} PCh",text(&v,"Reason"),v["Penalty"])));
   rows.push((119,clean(text(&v,"Detail"))));
  }
  16=>{
   let what=if u.choice<64{AWARDS[(u.choice-60)as usize]}else{REPORTS[(u.choice-64)as usize]};
   rows.push((90,format!("{}   ·   {}",text(&v,"Nick"),what)));
   rows.push((117,if u.choice<64{"Przyznać pochwałę?"}else{"Zgłosić do sprawdzenia? Bez automatycznej kary."}.into()));
  }
  17|18 if !v.is_null()=>{
   rows.push((76,format!("{} / {}   ·   {}",u.index+1,u.rows.len(),text(&v,"Status"))));
   rows.push((100,brief(&v)));rows.push((121,format!("{} pkt",v["Score"])));
  }
  _=>{}
 }
}
const TITLES:[&str;30]=["Wieśniak","Piechur","Łucznik","Włócznik","Tarczownik","Zbrojny","Jeździec","Giermek","Rycerz","Chorąży","Dziesiętnik","Setnik","Rotmistrz","Dowódca straży","Dowódca chorągwi","Dowódca grodu","Kasztelan","Wojewoda","Marszałek","Hetman","Wielki Hetman","Baron","Hrabia","Książę","Wielki Książę","Regent","Król","Wielki Król","Władca Królestw","Tzar"];

pub fn result12(sim:&crate::simulation::Simulation,mission:&crate::world::MissionWorld,
 entries:&std::collections::BTreeMap<String,std::sync::Arc<Vec<u8>>>,title:&str,id:&str,campaign:bool,at:u64)->Value{
            let mut h=blake3::Hasher::new();
            for (k,v) in entries{
                h.update(&(k.len() as u64).to_le_bytes());h.update(k.as_bytes());
                h.update(&(v.len() as u64).to_le_bytes());h.update(v.as_slice());
            }
            let score=sim.gameplay.score.get(&mission.player()).copied().unwrap_or(0);
            let run=serde_json::json!({"Map":blake3::hash(id.as_bytes()).to_hex().to_string(),
                "Digest":h.finalize().to_hex().to_string(),"Title":title.chars().filter(|c|!c.is_control()&&*c!='|').take(50).collect::<String>(),
                "Kind":if campaign{0}else{1},"Difficulty":mission.game_rules.difficulty,
                "Loaded":sim.gameplay.solo_load,"Cheats":mission.cheater||sim.gameplay.solo_cheat,
                "Ticks":(at/crate::gameplay::TICK_MS).max(1),"Score":score.saturating_add(50)/100,"Version":12});
            run
}

const NATIONS:[&str;5]=["Losowa","Europa","Arabia","Azja","Słowianie"];
fn nation(v:&Value)->&'static str{NATIONS[v["Civ"].as_u64().unwrap_or(0).min(4) as usize]}
pub(super) fn avatar16()->Option<usize>{
 let u=UI.lock().unwrap();
 if u.page==24{Some(pick(&u)["Avatar"].as_u64().unwrap_or(0) as usize%4)}else{None}
}
