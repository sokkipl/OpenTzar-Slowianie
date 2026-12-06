//! Native modal editor dialogs recreated from measured original dialog layouts.
//! Only our own controls/procedure are instantiated. No original DLL code runs.
#[derive(Clone,Debug)]
enum Kind{Label,Disabled,Button,Combo(Vec<String>,usize),Number(u32),Bounded(u32,u32),ReadOnly(String),Text(String),MultiText(String)}
#[derive(Clone,Debug)]
struct Control{id:u16,x:i16,y:i16,w:i16,h:i16,label:String,kind:Kind}
#[derive(Debug)]
struct Form{title:String,w:i16,h:i16,controls:Vec<Control>}
impl Form{
    fn add(&mut self,id:u16,rect:[i16;4],label:&str,kind:Kind){
        let [x,y,w,h]=rect;
        self.controls.push(Control{id,x,y,w,h,label:label.into(),kind});
    }
    fn label(&mut self,rect:[i16;4],label:&str){self.add(65535,rect,label,Kind::Label);}
    fn buttons(&mut self,ok:[i16;4],cancel:[i16;4]){
        self.add(1,ok,"OK",Kind::Button);
        self.add(2,cancel,"Anuluj",Kind::Button);
    }
}
fn new_form(sizes:&[usize],biomes:&[String],size:usize,biome:usize)->Form{
    // Original dialog 222, empty-map page 138. Supported fields only.
    let mut f=Form{title:"Nowa mapa".into(),w:249,h:166,controls:vec![]};
    f.label([7,7,76,10],"Pusta");
    f.add(1219,[89,7,99,10],"Losowa",Kind::Disabled);
    f.label([14,30,93,8],"Zestaw terenu:");
    f.add(1004,[14,40,130,80],"",Kind::Combo(biomes.to_vec(),biome));
    f.label([14,55,93,8],"Rozmiar:");
    f.add(1001,[14,65,130,90],"",Kind::Combo(sizes.iter().map(|n|format!("{n} × {n}")).collect(),size));
    f.label([14,91,218,29],"Tworzenie pustej mapy. Teren początkowy i dodatki zostaną ustawione zgodnie z obecnym generatorem OpenTzara.");
    f.buttons([61,145,50,14],[131,145,50,14]);f
}
const DISPLAY_ORDER:[usize;4]=[2,3,0,1];
fn resource_form(values:&[[u32;4];8])->Form{
    // Original kingdom resource page 231 within shell 234.
    // Preserve row and column coordinates, and do not invent unsupported presets.
    let mut f=Form{title:"Właściwości królestwa – Surowce".into(),w:432,h:242,controls:vec![]};
    for (x,label) in [(7,"Ogólne"),(155,"S&I"),(229,"Technologie"),(303,"Dyplomacja")]{
        f.add(65535,[x,7,73,14],label,Kind::Disabled);
    }
    f.label([81,10,75,10],"Surowce");
    f.label([39,32,90,8],"Królestwo");
    for (col,label) in ["Pożywienie","Drewno","Złoto","Kamień"].into_iter().enumerate(){
        f.label([141+46*col as i16,32,44,8],label);
    }
    for (i,row) in values.iter().enumerate(){
        let y=44+22*i as i16;
        f.label([39,y+2,90,10],&format!("Gracz {}",i+1));
        for (c,&index) in DISPLAY_ORDER.iter().enumerate(){
            f.add(2000+(i*4+c)as u16,[141+46*c as i16,y,42,12],"",Kind::Number(row[index]));
        }
    }
    f.label([322,46,99,48],"Wpisz ilość surowców od 0 do 1 000 000 000. OK zapisuje wszystkie pola jako jedną zmianę.");
    f.buttons([300,221,50,14],[375,221,50,14]);f
}
#[derive(Debug)]
pub enum Dialog<T>{Unavailable,Cancelled,Accepted(T)}
pub fn new_map(owner:isize,sizes:&[usize],biomes:&[String],size:usize,biome:usize)->Dialog<(usize,usize)>{
    if sizes.is_empty()||biomes.is_empty(){return Dialog::Unavailable;}
    match show(owner,new_form(sizes,biomes,size,biome)){
        Dialog::Accepted(v) if v.len()==2=>Dialog::Accepted((v[1]as usize,v[0]as usize)),
        Dialog::Accepted(_)=>Dialog::Unavailable,Dialog::Cancelled=>Dialog::Cancelled,Dialog::Unavailable=>Dialog::Unavailable
    }
}
pub fn resources(owner:isize,values:&[[u32;4];8])->Dialog<[[u32;4];8]>{
    match show(owner,resource_form(values)){
        Dialog::Accepted(v) if v.len()==32=>{
            let mut rows=*values;
            for i in 0..8{for (c,&index) in DISPLAY_ORDER.iter().enumerate(){rows[i][index]=v[i*4+c];}}
            Dialog::Accepted(rows)
        }
        Dialog::Accepted(_)=>Dialog::Unavailable,Dialog::Cancelled=>Dialog::Cancelled,Dialog::Unavailable=>Dialog::Unavailable
    }
}
use retzar::world::editor_catalog::workspace::ObjectStats;
fn stats_form(label:&str,id:u16,owner:u8,stats:ObjectStats)->Form{
    // Recreated classic modal layout, not a byte-for-byte original template.
    let mut f=Form{title:"Właściwości obiektu".into(),w:260,h:214,controls:vec![]};
    f.label([8,8,244,10],label);
    f.label([8,22,244,10],&format!("ID: {id}     Właściciel: {owner} (tylko odczyt)"));
    f.label([8,36,244,20],"Parametry: 0 = aktualny balans klasy; widzenie: 255 = balans, 0 = 5.");
    for (i,(label,value,max)) in [
        ("Punkty życia",stats.hp as u32,65535),
        ("Maks. punkty życia",stats.max_hp as u32,65535),
        ("Atak",stats.attack as u32,65535),
        ("Obrona",stats.defense as u32,65535),
        ("Pole widzenia",stats.sight as u32,255),
        ("Mana",stats.mana as u32,65535),
        ("Maks. mana",stats.max_mana as u32,65535),
    ].into_iter().enumerate(){
        let y=60+17*i as i16;
        f.label([12,y+2,130,10],label);
        f.add(3100+i as u16,[150,y,88,13],"",Kind::Bounded(value,max));
    }
    f.label([8,181,244,10],"Zakres 0–65535; widzenie 0–255. Mana: obie 0 lub obie > 0.");
    f.buttons([141,195,50,14],[201,195,50,14]);f
}
use retzar::world::editor_catalog::hero::{Identity,Equipment};
fn equipment_form(id:u16,old:Equipment)->Form{
    let mut f=Form{title:format!("Wyposażenie – przedmiot #{id}"),w:320,h:128,controls:vec![]};
    for (i,(label,value,max)) in [("Atak wręcz",old.melee as u32,255),("Atak dystansowy",old.ranged as u32,255),("Obrona",old.defence as u32,65535)].into_iter().enumerate(){
        let y=10+i as i16*23;
        f.label([8,y+2,170,12],label);f.add(6830+i as u16,[184,y,128,14],"",Kind::Bounded(value,max));
    }
    f.label([8,82,304,16],"Wartości przedmiotu na ziemi; nie przypisuje właściciela.");
    f.buttons([202,106,50,14],[262,106,50,14]);f
}
pub fn equipment(owner:isize,id:u16,old:Equipment)->Dialog<Equipment>{
    match show(owner,equipment_form(id,old)){
        Dialog::Accepted(v) if v.len()==3&&v[0]<=255&&v[1]<=255&&v[2]<=65535=>Dialog::Accepted(Equipment{melee:v[0]as u8,ranged:v[1]as u8,defence:v[2]as u16}),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}

/// Choose one addition or removal from a specific unit's starting inventory.
pub fn initial_inventory(owner:isize,id:u16,assigned:&[(u16,String)],available:&[(u16,String)])->Dialog<(u16,bool)>{
    let mut choices=Vec::new();
    if !available.is_empty(){choices.push(("Dodaj przedmiot",true));}
    if !assigned.is_empty(){choices.push(("Usuń przypisanie przedmiotu",false));}
    let add=match campaign_combo(owner,"Ekwipunek startowy",&format!("Jednostka #{id} – przypisanych: {}",assigned.len()),choices.iter().map(|(s,_)|(*s).into()).collect()){
        Dialog::Accepted(i)=>match choices.get(i){Some((_,add))=>*add,None=>return Dialog::Unavailable},
        Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
    };
    let list=if add{available}else{assigned};
    match campaign_combo(owner,"Ekwipunek startowy","Wybierz przedmiot:",list.iter().map(|(_,label)|label.clone()).collect()){
        Dialog::Accepted(i)=>list.get(i).map(|(id,_)|Dialog::Accepted((*id,add))).unwrap_or(Dialog::Unavailable),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
pub fn campaign_carry(owner:isize,id:u16,old:bool)->Dialog<bool>{
    let mut f=Form{title:format!("Bohater kampanii #{id}"),w:350,h:112,controls:vec![]};
    f.label([8,8,334,30],"W kolejnej misji umieść jednostkę o identycznej nazwie i zaznacz tę samą opcję.");
    f.add(6840,[8,43,334,60],"",Kind::Combo(vec!["Nie przenoś".into(),"Przenieś stan bohatera między misjami".into()],usize::from(old)));
    f.buttons([232,90,50,14],[292,90,50,14]);
    match show(owner,f){Dialog::Accepted(v) if v.len()==1&&v[0]<=1=>Dialog::Accepted(v[0]!=0),Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable}
}
pub fn unit_level(owner:isize,id:u16,level:u16)->Dialog<u16>{
    let mut f=Form{title:format!("Poziom początkowy jednostki #{id}"),w:300,h:90,controls:vec![]};
    f.label([8,8,284,14],"Poziom doświadczenia (0–65535):");
    f.add(6800,[8,28,284,14],"",Kind::Bounded(level as u32,65535));
    f.buttons([182,68,50,14],[242,68,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if v.len()==1&&v[0]<=65535=>Dialog::Accepted(v[0]as u16),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
fn identity_form(id:u16,old:&Identity,small:&[String],large:&[String])->Form{
    let mut f=Form{title:format!("Nazwa i portrety obiektu #{id}"),w:370,h:162,controls:vec![]};
    f.label([8,8,100,12],"Nazwa:");
    f.add(6810,[108,6,254,14],"",Kind::Text(old.name.clone()));
    f.label([8,30,100,12],"Przydomek:");
    f.add(6811,[108,28,254,14],"",Kind::Text(old.subtitle.clone()));
    for (i,(label,list,old)) in [("Portret 48×48",small,&old.portrait),("Portret 96×96",large,&old.portrait_large)].into_iter().enumerate(){
        let y=52+i as i16*23;
        f.label([8,y+2,100,12],label);
        let labels=list.iter().map(|n|if n.is_empty(){"Brak / domyślny".into()}else{n.clone()}).collect();
        f.add(6812+i as u16,[108,y,254,120],"",Kind::Combo(labels,list.iter().position(|n|n==old).unwrap_or(0)));
    }
    f.label([8,101,354,25],"Nazwy: do 31 bajtów w kodowaniu gry. Portrety wybierane z BMP zapisanych w tej mapie.");
    f.buttons([252,140,50,14],[312,140,50,14]);f
}
fn identity_values(v:&[u32],small:&[String],large:&[String])->Option<Identity>{
    // Controls are returned in form order; every text is length-prefixed UTF-16.
    let mut at=0usize;
    let mut take_text=||{
        let n=*v.get(at)? as usize;at+=1;
        let end=at.checked_add(n)?;let chars=v.get(at..end)?.iter().map(|&u|u16::try_from(u).ok()).collect::<Option<Vec<_>>>()?;
        at=end;String::from_utf16(&chars).ok()
    };
    let name=take_text()?;let subtitle=take_text()?;
    if v.len()!=at+2{return None;}
    Some(Identity{name,subtitle,portrait:small.get(v[at]as usize)?.clone(),portrait_large:large.get(v[at+1]as usize)?.clone()})
}
pub fn object_identity(owner:isize,id:u16,old:&Identity,mut small:Vec<String>,mut large:Vec<String>)->Dialog<Identity>{
    for (list,prev) in [(&mut small,&old.portrait),(&mut large,&old.portrait_large)]{
        list.sort();list.dedup();list.retain(|n|!n.is_empty());list.insert(0,String::new());
        if !list.contains(prev){list.push(prev.clone());}
    }
    match show(owner,identity_form(id,old,&small,&large)){
        Dialog::Accepted(v)=>identity_values(&v,&small,&large).map_or(Dialog::Unavailable,Dialog::Accepted),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
pub fn object_stats(owner:isize,label:&str,id:u16,player:u8,stats:ObjectStats)->Dialog<ObjectStats>{
    match show(owner,stats_form(label,id,player,stats)){
        Dialog::Accepted(v) if v.len()==7&&v.iter().all(|n|*n<=65535)&&v[4]<=255=>
            Dialog::Accepted(ObjectStats{hp:v[0]as u16,max_hp:v[1]as u16,attack:v[2]as u16,defense:v[3]as u16,sight:v[4]as u8,mana:v[5]as u16,max_mana:v[6]as u16}),
        Dialog::Accepted(_)=>Dialog::Unavailable,Dialog::Cancelled=>Dialog::Cancelled,Dialog::Unavailable=>Dialog::Unavailable,
    }
}
use retzar::world::editor_catalog::workspace::ScenarioSettings;
fn scenario_form(settings:ScenarioSettings)->Form{
    let mut f=Form{title:"Ustawienia scenariusza".into(),w:260,h:140,controls:vec![]};
    f.label([8,8,244,10],"Reguły mapy");
    f.label([12,30,110,10],"Mgła wojny:");
    f.add(4100,[130,27,118,65],"",Kind::Combo(vec!["Włączona".into(),"Wyłączona".into()],usize::from(settings.no_fog)));
    f.label([12,52,110,10],"Odkrycie mapy:");
    f.add(4101,[130,49,118,65],"",Kind::Combo(vec!["Nieodkryta".into(),"Odkryta".into()],usize::from(settings.explored)));
    f.label([12,74,110,10],"Limit populacji:");
    f.add(4102,[130,71,118,13],"",Kind::Bounded(settings.population as u32,65535));
    f.label([12,93,236,16],"Wartości nagłówka mapy. Kampania może stosować własne reguły.");
    f.buttons([141,118,50,14],[201,118,50,14]);f
}
pub fn scenario_settings(owner:isize,settings:ScenarioSettings)->Dialog<ScenarioSettings>{
    match show(owner,scenario_form(settings)){
        Dialog::Accepted(v) if v.len()==3&&v[0]<=1&&v[1]<=1&&v[2]<=65535=>
            Dialog::Accepted(ScenarioSettings{no_fog:v[0]!=0,explored:v[1]!=0,population:v[2]as u16}),
        Dialog::Accepted(_)=>Dialog::Unavailable,Dialog::Cancelled=>Dialog::Cancelled,Dialog::Unavailable=>Dialog::Unavailable,
    }
}
pub fn script_inspector(owner:isize,report:&str)->bool{
    let mut f=Form{title:"Zdarzenia, akcje i reguły – podgląd".into(),w:440,h:270,controls:vec![]};
    f.label([8,8,422,13],"Odczyt skryptów przez silnik OpenTzar. Na razie tylko do odczytu.");
    f.add(4200,[8,26,424,214],"",Kind::ReadOnly(report.replace('\n',"\r\n")));
    f.add(1,[380,248,52,14],"Zamknij",Kind::Button);
    !matches!(show(owner,f),Dialog::Unavailable)
}
use retzar::world::editor_catalog::triggers::{Trigger,TriggerWhen,TriggerAction,DiplomaticRelation,validate_message,MAX_DELAY_SECONDS,MIN_WAVE_SECONDS};
fn trigger_form(selected:Option<u16>,players:&[(u8,String)],spawn:bool,area:bool,group_count:usize,movement:bool,ownership:bool,attack:bool,quests:bool)->Form{
    let mut f=Form{title:"Nowy wyzwalacz".into(),w:300,h:218,controls:vec![]};
    f.label([8,8,284,10],"Zdarzenie → akcja → reguła");
    f.label([12,32,90,10],"Warunek:");
    let mut when=vec!["Rozpoczęcie mapy".into(),"Po upływie czasu od startu".into()];
    if let Some(id)=selected{
        when.push(format!("Zniszczenie obiektu #{id}"));
        if area{when.push(format!("Jednostka #{id} w obszarze"));}
    }
    if group_count>1{
        when.push(format!("Dowolna z {group_count} jednostek w obszarze"));
        when.push(format!("Wszystkie {group_count} jednostek w obszarze"));
    }
    if spawn&&!players.is_empty(){when.push("Cyklicznie (tylko posiłki)".into());}
    if let Some(id)=selected{when.push(format!("Obiekt #{id} istnieje"));}
    for (id,name) in players{when.push(format!("Porażka G{id} {name}"));when.push(format!("Zwycięstwo G{id} {name}"));}
    f.add(5100,[110,29,177,100],"",Kind::Combo(when,0));
    f.label([12,54,90,10],"Akcja:");
    let mut actions=vec!["Wyświetl komunikat".into()];
    for (id,name) in players{
        actions.push(format!("Zwycięstwo – G{id} {name}"));
        actions.push(format!("Porażka – G{id} {name}"));
    }
    if spawn&&!players.is_empty(){actions.push("Utwórz jednostki / posiłki".into());}
    if movement{actions.push("Przesuń zaznaczone jednostki".into());actions.push("Patroluj zaznaczonymi jednostkami".into());}
    if attack{actions.push("Zaatakuj wskazany obiekt".into());}
    if ownership{
        for (id,name) in players{actions.push(format!("Przekaż zaznaczone obiekty – G{id} {name}"));}
    }
    actions.push("Dodaj cel misji".into());
    if quests{actions.push("Zakończ cel misji".into());}
    if players.len()>1{actions.push("Zmień relację dyplomatyczną".into());}
    actions.push("Przejdź do następnej misji (WCM)".into());
    if !players.is_empty(){actions.push("Zmień status zwycięstwa/porażki".into());}
    if ownership{actions.push("Zniszcz zaznaczone obiekty".into());}
    if movement{actions.push("Zablokuj zaznaczone jednostki".into());actions.push("Odblokuj zaznaczone jednostki".into());}
    f.add(5101,[110,51,177,120],"",Kind::Combo(actions,0));
    f.label([12,77,190,10],"Czas / odstęp (sekundy, 1–86400):");
    f.add(5103,[210,74,77,13],"",Kind::Bounded(60,MAX_DELAY_SECONDS));
    f.label([12,99,270,10],"Treść komunikatu lub celu (do 500 znaków):");
    f.add(5102,[12,112,275,14],"",Kind::Text("Witaj w scenariuszu!".into()));
    f.label([12,136,275,44],"Nowy wyzwalacz otrzyma własne nazwy i zostanie dodany do istniejących reguł. Najpierw ukończ rozmieszczenie obiektów: edycja obiektów na mapach ze skryptami jest jeszcze ograniczona.");
    f.buttons([180,197,50,14],[240,197,50,14]);f
}
// The generic dialog returns combo indices followed by UTF-16 length and text.
// Only the message action needs text validation; Win/Lose ignore this field.
fn wave_form_error(form:&Form,values:&[u32])->Option<&'static str>{
    let choice=|id,index:usize|form.controls.iter().find_map(|c|match &c.kind{
        Kind::Combo(v,_) if c.id==id=>v.get(*values.get(index)? as usize).map(String::as_str),_=>None,
    });
    if choice(5100,0)==Some("Cyklicznie (tylko posiłki)"){
        if choice(5101,1)!=Some("Utwórz jednostki / posiłki"){return Some("Wybierz akcję Utwórz jednostki / posiłki.");}
        if values.get(2).is_none_or(|n|!(MIN_WAVE_SECONDS..=MAX_DELAY_SECONDS).contains(n)){return Some("Odstęp fal: 10–86400 sekund.");}
    }
    None
}
fn quest_text_selected(form:&Form,values:&[u32])->bool{
    form.controls.iter().any(|c|matches!(&c.kind,Kind::Combo(v,_) if c.id==5101&&values.get(1).and_then(|i|v.get(*i as usize)).is_some_and(|s|s=="Dodaj cel misji")))
}
fn trigger_message_error(values:&[u32])->Option<String>{
    if values.get(1)!=Some(&0){return None;}
    if values.len()<3||values.len()!=3+values[2]as usize{return Some("Nieprawidłowa treść komunikatu".into());}
    let units=values[3..].iter().map(|&u|u as u16).collect::<Vec<_>>();
    match String::from_utf16(&units){
        Ok(message)=>validate_message(&message).err().map(|e|e.to_string()),
        Err(_)=>Some("Nieprawidłowa treść komunikatu".into()),
    }
}
fn spawn_form(players:&[(u8,String)],units:&[(u8,u16,String)],side:u16,existing:Option<&TriggerAction>,picked:Option<[u16;4]>)->Form{
    let mut f=Form{title:"Utwórz jednostki / posiłki".into(),w:320,h:198,controls:vec![]};
    let max=u32::from(side.saturating_sub(1));let centre=max/2;
    let (unit,player,count,rect)=match existing{
        Some(TriggerAction::Spawn{class,count,owner,nation,rect})=>{
            f.title="Edytuj posiłki".into();
            (units.iter().position(|(n,c,_)|n==nation&&c==class).unwrap_or(0),players.iter().position(|(id,_)|id==owner).unwrap_or(0),u32::from(*count),rect.map(u32::from))
        }
        _=>(0,0,5,[centre.saturating_sub(2),centre.saturating_sub(2),(centre+2).min(max),(centre+2).min(max)]),
    };
    let rect=picked.filter(|r|r.iter().all(|&v|v<side)&&r[0]<=r[2]&&r[1]<=r[3]).map(|r|r.map(u32::from)).unwrap_or(rect);
    f.label([8,8,304,10],"Jednostka i nacja (z aktywnego katalogu gry):");
    f.add(5500,[8,21,304,130],"",Kind::Combo(units.iter().map(|(_,_,label)|label.clone()).collect(),unit));
    f.label([8,43,120,10],"Królestwo:");
    f.add(5501,[130,40,182,100],"",Kind::Combo(players.iter().map(|(id,name)|format!("G{id} {name}")).collect(),player));
    f.label([8,65,120,10],"Liczba jednostek (1–1000):");
    f.add(5502,[130,62,70,13],"",Kind::Bounded(count,1000));
    f.label([8,85,304,10],&format!("Obszar pojawienia się: współrzędne 0–{max} (włącznie)"));
    for (i,label) in ["X1","Y1","X2","Y2"].into_iter().enumerate(){
        let x=8+i as i16*76;
        f.label([x,103,23,10],label);
        f.add(5503+i as u16,[x,116,68,13],"",Kind::Bounded(rect[i],max));
    }
    f.label([8,137,304,28],"Silnik losuje pola w tym prostokącie. Zostaw wolny teren; zajęte pola mogą ograniczyć liczbę utworzonych jednostek.");
    f.buttons([202,176,50,14],[262,176,50,14]);f
}
fn spawn_values(v:&[u32],players:&[(u8,String)],units:&[(u8,u16,String)],side:u16)->Option<TriggerAction>{
    if v.len()!=7||!(1..=1000).contains(&v[2])||v[3..].iter().any(|&n|n>=u32::from(side))||v[3]>v[5]||v[4]>v[6]{return None;}
    let &(nation,class,_)=units.get(v[0]as usize)?;
    let owner=players.get(v[1]as usize)?.0;
    Some(TriggerAction::Spawn{class,count:v[2]as u16,owner,nation,rect:[v[3]as u16,v[4]as u16,v[5]as u16,v[6]as u16]})
}
fn move_form(side:u16,picked:Option<[u16;4]>,count:usize)->Form{
    let mut f=Form{title:"Rozkaz ruchu".into(),w:320,h:128,controls:vec![]};
    let max=u32::from(side.saturating_sub(1));let centre=max/2;
    let rect=picked.filter(|r|r.iter().all(|&v|v<side)&&r[0]<=r[2]&&r[1]<=r[3]).map(|r|r.map(u32::from)).unwrap_or([centre;4]);
    f.label([8,8,304,16],&format!("Cel ruchu dla {count} jednostek (pola 0–{max})."));
    for (i,label) in ["X1","Y1","X2","Y2"].into_iter().enumerate(){
        let x=8+i as i16*76;
        f.label([x,32,23,10],label);
        f.add(5700+i as u16,[x,45,68,13],"",Kind::Bounded(rect[i],max));
    }
    f.label([8,68,304,24],"Jednostki otrzymają natywny rozkaz ruchu. Wybierz dostępny teren.");
    f.buttons([202,106,50,14],[262,106,50,14]);f
}
fn move_values(v:&[u32],ids:&[u16],side:u16)->Option<TriggerAction>{
    if v.len()!=4||ids.is_empty()||v.iter().any(|&n|n>=u32::from(side))||v[0]>v[2]||v[1]>v[3]{return None;}
    Some(TriggerAction::Move{ids:ids.to_vec(),rect:[v[0]as u16,v[1]as u16,v[2]as u16,v[3]as u16]})
}
fn status_form(players:&[(u8,String)])->Form{
    let mut f=Form{title:"Status gracza w scenariuszu".into(),w:320,h:128,controls:vec![]};
    f.label([8,10,110,10],"Królestwo:");
    f.add(6500,[120,7,192,100],"",Kind::Combo(players.iter().map(|(id,name)|format!("G{id} {name}")).collect(),0));
    f.label([8,35,110,10],"Nie może wygrać:");
    f.add(6501,[120,32,192,50],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],1));
    f.label([8,60,110,10],"Nie może przegrać:");
    f.add(6502,[120,57,192,50],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],0));
    f.buttons([202,106,50,14],[262,106,50,14]);f
}
fn status_values(v:&[u32],players:&[(u8,String)])->Option<TriggerAction>{
    if v.len()!=3||v[1]>1||v[2]>1{return None;}
    Some(TriggerAction::Status{kingdom:players.get(v[0]as usize)?.0,cannot_win:v[1]==1,cannot_lose:v[2]==1})
}
fn diplomacy_form(players:&[(u8,String)])->Form{
    let mut f=Form{title:"Zmień relację dyplomatyczną".into(),w:320,h:148,controls:vec![]};
    let names=players.iter().map(|(id,name)|format!("G{id} {name}")).collect::<Vec<_>>();
    f.label([8,10,90,10],"Królestwo od:");
    f.add(6000,[102,7,210,100],"",Kind::Combo(names.clone(),0));
    f.label([8,35,90,10],"Królestwo do:");
    f.add(6001,[102,32,210,100],"",Kind::Combo(names,1));
    f.label([8,60,90,10],"Relacja:");
    f.add(6002,[102,57,210,70],"",Kind::Combo(vec!["Wróg".into(),"Neutralność".into(),"Sojusz".into()],2));
    f.label([8,84,304,30],"Wypowiedzenie wojny działa jednostronnie. Neutralność i sojusz wymagają dwóch zgodnych ofert.");
    f.buttons([202,126,50,14],[262,126,50,14]);f
}
use retzar::world::editor_catalog::workspace::InitialDiplomacy;
fn initial_diplomacy_form(from:u8,to:u8,word:u32,diagonal:u32)->Form{
    let mut f=Form{title:format!("Dyplomacja początkowa G{from} → G{to}"),w:340,h:218,controls:vec![]};
    let relation=match DiplomaticRelation::from_attitude(word){DiplomaticRelation::Enemy=>0,DiplomaticRelation::Neutral=>1,DiplomaticRelation::Ally=>2};
    f.label([8,10,140,10],"Relacja:");
    f.add(6400,[154,7,178,70],"",Kind::Combo(vec!["Wróg".into(),"Neutralność".into(),"Sojusz".into()],relation));
    for (i,(label,bit)) in [("Wspólna wizja",1),("Wspólne zasoby",2),("Sterowanie jednostkami",4),("Wspólne zwycięstwo G źródłowego",8)].into_iter().enumerate(){
        let y=35+i as i16*23;
        f.label([8,y,145,10],label);
        let set=if bit==8{diagonal&8!=0}else{word&bit!=0};
        f.add(6401+i as u16,[154,y-3,178,50],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],usize::from(set)));
    }
    f.label([8,127,145,10],"Zastosuj także odwrotnie:");
    f.add(6405,[154,124,178,50],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],1));
    f.label([8,151,324,37],"Współdzielenie wizji, zasobów i jednostek działa tylko dla sojuszu. Wspólne zwycięstwo dotyczy królestwa źródłowego.");
    f.buttons([222,196,50,14],[282,196,50,14]);f
}
fn initial_diplomacy_values(from:u8,to:u8,v:&[u32])->Option<InitialDiplomacy>{
    if v.len()!=6||from==to||!(1..=8).contains(&from)||!(1..=8).contains(&to)||v[1..].iter().any(|&x|x>1){return None;}
    let relation=match v[0]{0=>DiplomaticRelation::Enemy,1=>DiplomaticRelation::Neutral,2=>DiplomaticRelation::Ally,_=>return None};
    let sharing=if relation==DiplomaticRelation::Ally{v[1]|v[2]<<1|v[3]<<2}else{0};
    Some(InitialDiplomacy{from,to,relation,sharing,mutual:v[5]==1,shared_victory:v[4]==1})
}
pub fn initial_diplomacy(owner:isize,players:&[(u8,String)],matrix:&[u32;64])->Dialog<InitialDiplomacy>{
    if players.len()<2{return Dialog::Unavailable;}
    let mut pairs=Vec::new();
    for (a,an) in players{for (b,bn) in players{if a!=b{pairs.push((*a,*b,format!("G{a} {an} → G{b} {bn}")));}}}
    let i=match campaign_combo(owner,"Dyplomacja początkowa","Wybierz dwa aktywne królestwa:",pairs.iter().map(|(_,_,s)|s.clone()).collect()){
        Dialog::Accepted(i)=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
    };
    let Some(&(from,to,_))=pairs.get(i)else{return Dialog::Unavailable;};
    let a=from as usize-1;let b=to as usize-1;
    match show(owner,initial_diplomacy_form(from,to,matrix[a*8+b],matrix[a*9])){
        Dialog::Accepted(v)=>initial_diplomacy_values(from,to,&v).map_or(Dialog::Unavailable,Dialog::Accepted),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
fn diplomacy_values(v:&[u32],players:&[(u8,String)])->Option<TriggerAction>{
    if v.len()!=3{return None;}
    let from=players.get(v[0]as usize)?.0;let to=players.get(v[1]as usize)?.0;
    if from==to{return None;}
    let relation=match v[2]{0=>DiplomaticRelation::Enemy,1=>DiplomaticRelation::Neutral,2=>DiplomaticRelation::Ally,_=>return None};
    Some(TriggerAction::Diplomacy{from,to,relation})
}
pub fn create_trigger(owner:isize,selected:Option<u16>,players:&[(u8,String)],units:&[(u8,u16,String)],side:u16,picked:Option<[u16;4]>,selected_unit:bool,group:&[u16],ownership_ids:&[u16],targets:&[(u16,String)],quests:&[(String,String)],action_only:bool,conversations:&[String],media:&[Vec<String>;3])->Dialog<Trigger>{
    let movers=if group.len()>1{group.to_vec()}else if selected_unit{selected.into_iter().collect()}else{vec![]};
    let group=if selected.is_none()&&picked.is_some()&&group.len()>1{group}else{&[]};
    let spawn=!units.is_empty()&&!players.is_empty()&&side>0;
    let move_index=1+players.len()*2+usize::from(spawn);
    let movement=!movers.is_empty()&&side>0;
    let targets=targets.iter().filter(|(id,_)|!movers.contains(id)).collect::<Vec<_>>();
    let attack=movement&&!targets.is_empty();
    let attack_index=move_index+2*usize::from(movement);
    let owner_index=attack_index+usize::from(attack);
    let ownership=!ownership_ids.is_empty()&&!players.is_empty();
    let quest_index=owner_index+if ownership{players.len()}else{0};
    let diplomacy_index=quest_index+1+usize::from(!quests.is_empty());
    let transition_index=diplomacy_index+usize::from(players.len()>1);
    let status_index=transition_index+1;
    let destroy_index=status_index+usize::from(!players.is_empty());
    let lock_index=destroy_index+usize::from(ownership);
    let story_index=lock_index+2*usize::from(movement);
    let repeat_index=2+if group.len()>1{2}else if selected.is_some(){1+usize::from(selected_unit&&picked.is_some())}else{0};
    let exists_index=repeat_index+usize::from(spawn);
    let outcome_index=exists_index+usize::from(selected.is_some());
    let mut form=trigger_form(selected,players,spawn,selected_unit&&picked.is_some(),group.len(),movement,ownership,attack,!quests.is_empty());
    for c in &mut form.controls{
        if c.id==5101{if let Kind::Combo(items,_)=&mut c.kind{
            items.push("Narracja z obrazem, dźwiękiem i muzyką".into());
            if !conversations.is_empty(){items.push("Uruchom rozmowę postaci".into());}
        }}
    }
    let destroyed_index=outcome_index+players.len()*2;
    if ownership_ids.len()>1&&!action_only{
        for c in &mut form.controls{
            if c.id==5100{if let Kind::Combo(items,_)=&mut c.kind{
                items.push(format!("Zniszczono dowolny z {} obiektów",ownership_ids.len()));
                items.push(format!("Zniszczono wszystkie {} obiekty",ownership_ids.len()));
            }}
        }
    }
    if action_only{
        form.title="Dodaj akcję do istniejącego wyzwalacza".into();
        for c in &mut form.controls{
            if c.id==5100{c.kind=Kind::Combo(vec!["Istniejący warunek (bez zmian)".into()],0);}
        }
    }
    match show(owner,form){
        Dialog::Accepted(v) if v.len()>=4&&v.len()==4+v[3]as usize=>{
            let when=match v[0]{
                n if ownership_ids.len()>1&&!action_only&&(n as usize==destroyed_index||n as usize==destroyed_index+1)=>{
                    TriggerWhen::GroupDestroyed{ids:ownership_ids.to_vec(),all:n as usize==destroyed_index+1}
                }
                n if n as usize>=outcome_index=>{
                    let offset=n as usize-outcome_index;
                    let Some((player,_))=players.get(offset/2)else{return Dialog::Unavailable;};
                    TriggerWhen::KingdomOutcome{player:*player,won:offset%2==1}
                }
                n if selected.is_some()&&n as usize==exists_index=>TriggerWhen::Exists(selected.unwrap()),
                n if spawn&&n as usize==repeat_index=>{
                    if v[1]as usize!=1+players.len()*2||!(MIN_WAVE_SECONDS..=MAX_DELAY_SECONDS).contains(&v[2]){return Dialog::Unavailable;}
                    TriggerWhen::Every(v[2])
                }
                0=>TriggerWhen::Start,
                1 if (1..=MAX_DELAY_SECONDS).contains(&v[2])=>TriggerWhen::After(v[2]),
                2|3 if group.len()>1=>match picked{Some(rect)=>TriggerWhen::GroupInArea{ids:group.to_vec(),all:v[0]==3,rect},None=>return Dialog::Unavailable},
                2=>match selected{Some(id)=>TriggerWhen::Destroyed(id),None=>return Dialog::Unavailable},
                3 if selected_unit=>match (selected,picked){(Some(id),Some(rect))=>TriggerWhen::InArea{id,rect},_=>return Dialog::Unavailable},
                _=>return Dialog::Unavailable,
            };
            let action=if v[1]as usize==story_index{
                match story_dialog(owner,media){
                    Dialog::Accepted(action)=>action,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
                }
            }else if !conversations.is_empty()&&v[1]as usize==story_index+1{
                match campaign_combo(owner,"Rozmowa","Wybierz rozmowę zapisaną w mapie:",conversations.to_vec()){
                    Dialog::Accepted(i)=>match conversations.get(i){Some(name)=>TriggerAction::Conversation(name.clone()),None=>return Dialog::Unavailable},
                    Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
                }
            }else if v[1]==0||v[1]as usize==quest_index{
                let units=v[4..].iter().map(|&u|u as u16).collect::<Vec<_>>();
                let Ok(message)=String::from_utf16(&units)else{return Dialog::Unavailable;};
                if v[1]==0{TriggerAction::Message(message)}else{TriggerAction::AddQuest(message)}
            }else if !quests.is_empty()&&v[1]as usize==quest_index+1{
                let mut form=Form{title:"Zakończ cel misji".into(),w:320,h:106,controls:vec![]};
                form.label([8,8,304,10],"Wybierz cel dodany przez inny wyzwalacz:");
                form.add(5900,[8,23,304,120],"",Kind::Combo(quests.iter().map(|(name,msg)|format!("{name}: {}",msg.chars().take(60).collect::<String>())).collect(),0));
                form.label([8,47,304,24],"Cel zostanie usunięty z listy zadań, gdy warunek zostanie spełniony.");
                form.buttons([202,84,50,14],[262,84,50,14]);
                match show(owner,form){
                    Dialog::Accepted(values) if values.len()==1=>match quests.get(values[0]as usize){
                        Some((name,_))=>TriggerAction::RemoveQuest(name.clone()),None=>return Dialog::Unavailable,
                    },
                    Dialog::Cancelled=>return Dialog::Cancelled,
                    _=>return Dialog::Unavailable,
                }
            }else if !players.is_empty()&&v[1]as usize==status_index{
                match show(owner,status_form(players)){
                    Dialog::Accepted(values)=>match status_values(&values,players){Some(action)=>action,None=>return Dialog::Unavailable},
                    Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
                }
            }else if ownership&&v[1]as usize==destroy_index{
                TriggerAction::Destroy{ids:ownership_ids.to_vec()}
            }else if movement&&(v[1]as usize==lock_index||v[1]as usize==lock_index+1){
                TriggerAction::Lock{ids:movers.clone(),unlock:v[1]as usize==lock_index+1}
            }else if v[1]as usize==transition_index{
                match campaign_text(owner,"Przejście do następnej misji","Wpisz nazwę pliku WMP bez rozszerzenia. Musi odpowiadać nazwie misji w WCM.","",false){
                    Dialog::Accepted(name) if retzar::world::editor_catalog::triggers::valid_mission_name(&name)=>TriggerAction::LoadMap(name),
                    Dialog::Cancelled=>return Dialog::Cancelled,
                    _=>return Dialog::Unavailable,
                }
            }else if players.len()>1&&v[1]as usize==diplomacy_index{
                match show(owner,diplomacy_form(players)){
                    Dialog::Accepted(values)=>match diplomacy_values(&values,players){Some(action)=>action,None=>return Dialog::Unavailable},
                    Dialog::Cancelled=>return Dialog::Cancelled,
                    Dialog::Unavailable=>return Dialog::Unavailable,
                }
            }else if ownership&&(v[1]as usize)>=owner_index&&(v[1]as usize)<quest_index{
                let Some((id,_))=players.get(v[1]as usize-owner_index)else{return Dialog::Unavailable;};
                TriggerAction::Owner{ids:ownership_ids.to_vec(),owner:*id}
            }else if attack&&v[1]as usize==attack_index{
                let mut form=Form{title:"Cel ataku".into(),w:320,h:106,controls:vec![]};
                form.label([8,8,304,10],"Wybierz jednostkę lub budynek:");
                form.add(5800,[8,23,304,120],"",Kind::Combo(targets.iter().map(|(_,label)|label.clone()).collect(),0));
                form.label([8,47,304,24],"Cel musi istnieć w chwili wykonania rozkazu. Silnik stosuje zwykłe zasady ataku.");
                form.buttons([202,84,50,14],[262,84,50,14]);
                match show(owner,form){
                    Dialog::Accepted(values) if values.len()==1=>match targets.get(values[0]as usize){
                        Some((id,_))=>TriggerAction::Attack{ids:movers.clone(),target:*id},None=>return Dialog::Unavailable,
                    },
                    Dialog::Cancelled=>return Dialog::Cancelled,
                    _=>return Dialog::Unavailable,
                }
            }else if movement&&(v[1]as usize==move_index||v[1]as usize==move_index+1){
                let target=if matches!(&when,TriggerWhen::InArea{..}|TriggerWhen::GroupInArea{..}){None}else{picked};
                let patrol=v[1]as usize==move_index+1;
                let mut form=move_form(side,target,movers.len());
                if patrol{form.title="Rozkaz patrolowania".into();}
                match show(owner,form){
                    Dialog::Accepted(values)=>match move_values(&values,&movers,side){
                        Some(TriggerAction::Move{ids,rect}) if patrol=>TriggerAction::Patrol{ids,rect},
                        Some(action)=>action,None=>return Dialog::Unavailable,
                    },
                    Dialog::Cancelled=>return Dialog::Cancelled,
                    Dialog::Unavailable=>return Dialog::Unavailable,
                }
            }else if v[1]as usize==1+players.len()*2&&spawn{
                match show(owner,spawn_form(players,units,side,None,if matches!(&when,TriggerWhen::InArea{..}|TriggerWhen::GroupInArea{..}){None}else{picked})){
                    Dialog::Accepted(values)=>match spawn_values(&values,players,units,side){Some(action)=>action,None=>return Dialog::Unavailable},
                    Dialog::Cancelled=>return Dialog::Cancelled,
                    Dialog::Unavailable=>return Dialog::Unavailable,
                }
            }else{
                let n=v[1]as usize-1;
                let Some((id,_))=players.get(n/2)else{return Dialog::Unavailable;};
                if n%2==0{TriggerAction::Win(*id)}else{TriggerAction::Lose(*id)}
            };
            Dialog::Accepted(Trigger{when,action})
        }
        Dialog::Accepted(_)=>Dialog::Unavailable,Dialog::Cancelled=>Dialog::Cancelled,Dialog::Unavailable=>Dialog::Unavailable,
    }
}
use retzar::world::editor_catalog::ai_settings::Settings as AiSettings;
fn ai_form(player:u8,old:&AiSettings,scripts:&[(String,String)])->Form{
    let mut f=Form{title:format!("G{player} – konfiguracja AI"),w:380,h:148,controls:vec![]};
    let mode=if old.computer{usize::from(old.mode.min(3))+1}else{0};
    f.label([8,10,110,12],"Sterowanie:");
    f.add(6700,[120,8,252,95],"",Kind::Combo(vec![
        "Człowiek".into(),"Komputer – bez działań".into(),"Komputer – gospodarka".into(),
        "Komputer – wojsko".into(),"Komputer – pełne AI".into()
    ],mode));
    f.label([8,36,110,12],"Skrypt AI:");
    let selected=scripts.iter().position(|(key,_)|key==&old.script).unwrap_or(0);
    f.add(6701,[120,34,252,120],"",Kind::Combo(scripts.iter().map(|(_,label)|label.clone()).collect(),selected));
    f.label([8,63,364,55],"Skrypt pochodzi z DATA\\AI. Pusty wybór używa domyślnego zachowania gry. Nie zmieniamy skryptów AI ani poziomu trudności całej misji.");
    f.buttons([262,126,50,14],[322,126,50,14]);f
}
fn ai_values(v:&[u32],scripts:&[(String,String)])->Option<AiSettings>{
    if v.len()!=2||v[0]>4{return None;}
    Some(AiSettings{computer:v[0]!=0,mode:v[0].saturating_sub(1)as u8,script:scripts.get(v[1]as usize)?.0.clone()})
}
pub fn choose_ai_player(owner:isize,players:&[(u8,String)])->Dialog<u8>{
    match campaign_combo(owner,"Konfiguracja AI","Wybierz aktywne królestwo:",players.iter().map(|(id,name)|format!("G{id}: {name}")).collect()){
        Dialog::Accepted(i)=>players.get(i).map(|(id,_)|Dialog::Accepted(*id)).unwrap_or(Dialog::Unavailable),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
pub fn ai_settings(owner:isize,player:u8,old:&AiSettings,available:&[(String,String)])->Dialog<AiSettings>{
    let mut scripts=available.to_vec();
    if scripts.is_empty(){scripts.push((String::new(),"Domyślny".into()));}
    if !scripts.iter().any(|(key,_)|key==&old.script){scripts.push((old.script.clone(),format!("{} (z mapy)",old.script)));}
    match show(owner,ai_form(player,old,&scripts)){
        Dialog::Accepted(v)=>ai_values(&v,&scripts).map_or(Dialog::Unavailable,Dialog::Accepted),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
use retzar::world::editor_catalog::technology::{Lists,LABELS,valid_name};
const TECH_PAGE:usize=10;
fn technology_form(player:u8,category:usize,items:&[(String,String)],current:&[String])->Form{
    let mut f=Form{title:format!("G{player} – {}",LABELS[category]),w:380,h:52+items.len()as i16*20,controls:vec![]};
    f.label([8,8,364,12],if category==4{"Tak = badanie ukończone przed startem."}else{"Tak = zakaz danego rozkazu w scenariuszu."});
    for (i,(name,label)) in items.iter().enumerate(){
        let y=24+i as i16*20;
        f.label([8,y+2,238,12],label);
        f.add(6600+i as u16,[250,y,122,50],"",Kind::Combo(vec!["Nie".into(),"Tak".into()],usize::from(current.contains(name))));
    }
    let y=f.h-22;
    f.buttons([262,y,50,14],[322,y,50,14]);f
}
fn technology_values(current:&[String],items:&[(String,String)],values:&[u32])->Option<Vec<String>>{
    if items.len()!=values.len()||values.iter().any(|&v|v>1){return None;}
    let mut result=current.to_vec();
    for ((name,_),&value) in items.iter().zip(values){
        if value==0{result.retain(|n|n!=name);}
        else if !result.contains(name){if !valid_name(name){return None;}result.push(name.clone());}
    }
    Some(result)
}
pub fn technology_dialog(owner:isize,players:&[(u8,String)],catalogue:&[Vec<(String,String)>;5],lists:&Lists)->Dialog<(u8,Lists)>{
    let player=match campaign_combo(owner,"Technologie królestwa","Wybierz aktywnego gracza:",players.iter().map(|(id,name)|format!("G{id}: {name}")).collect()){
        Dialog::Accepted(i)=>match players.get(i){Some((id,_))=>*id,None=>return Dialog::Unavailable},
        Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
    };
    if !(1..=8).contains(&player){return Dialog::Unavailable;}
    let category=match campaign_combo(owner,"Technologie królestwa","Wybierz typ ograniczenia:",LABELS.iter().map(|s|(*s).into()).collect()){
        Dialog::Accepted(i) if i<5=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
    };
    let p=player as usize-1;let current=&lists[category][p];
    let mut choices=std::collections::BTreeMap::new();
    for (name,label) in &catalogue[category]{choices.insert(name.clone(),label.clone());}
    for name in current{choices.entry(name.clone()).or_insert_with(||format!("{name} (z mapy)"));}
    let items=choices.into_iter().collect::<Vec<_>>();
    if items.is_empty(){return Dialog::Unavailable;}
    let page=if items.len()>TECH_PAGE{
        match campaign_combo(owner,"Technologie królestwa","Wybierz stronę listy:",items.chunks(TECH_PAGE).enumerate().map(|(i,c)|format!("{}: {} – {}",i+1,c[0].0,c.last().unwrap().0)).collect()){
            Dialog::Accepted(i)=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
        }
    }else{0};
    let Some(items)=items.chunks(TECH_PAGE).nth(page)else{return Dialog::Unavailable;};
    match show(owner,technology_form(player,category,items,current)){
        Dialog::Accepted(v)=>match technology_values(current,items,&v){
            Some(row)=>{let mut result=lists.clone();result[category][p]=row;Dialog::Accepted((player,result))}
            None=>Dialog::Unavailable
        },
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable,
    }
}

pub fn edit_trigger_step(owner:isize,choices:&[(String,Vec<(String,String)>)])->Dialog<(String,String,retzar::world::editor_catalog::triggers::StepEdit)>{
    use retzar::world::editor_catalog::triggers::StepEdit;
    let r=match campaign_combo(owner,"Edycja kolejności akcji","Wybierz wyzwalacz wieloakcyjny:",choices.iter().map(|(name,steps)|format!("{name}: {} akcji",steps.len())).collect()){
        Dialog::Accepted(i)=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
    };
    let Some((rule,steps))=choices.get(r)else{return Dialog::Unavailable;};
    let i=match campaign_combo(owner,"Wybierz akcję","Kroki w kolejności wykonania:",steps.iter().enumerate().map(|(i,(_,label))|format!("{}. {label}",i+1)).collect()){
        Dialog::Accepted(i)=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable,
    };
    let Some((name,_))=steps.get(i)else{return Dialog::Unavailable;};
    let mut ops=Vec::new();
    if i>0{ops.push(("Przesuń o jeden krok w górę",StepEdit::Up));}
    if i+1<steps.len(){ops.push(("Przesuń o jeden krok w dół",StepEdit::Down));}
    ops.push(("Usuń tę akcję",StepEdit::Remove));
    match campaign_combo(owner,"Operacja na akcji","Warunek i pozostałe akcje zostaną zachowane:",ops.iter().map(|(label,_)|(*label).into()).collect()){
        Dialog::Accepted(i)=>ops.get(i).map(|(_,op)|Dialog::Accepted((rule.clone(),name.clone(),*op))).unwrap_or(Dialog::Unavailable),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
pub fn choose_trigger_chain(owner:isize,choices:&[(String,String)])->Dialog<String>{
    match campaign_combo(owner,"Wybierz wyzwalacz","Nowa akcja wykona się po dotychczasowych:",choices.iter().map(|(name,label)|format!("{name}: {label}")).collect()){
        Dialog::Accepted(i)=>choices.get(i).map(|(name,_)|Dialog::Accepted(name.clone())).unwrap_or(Dialog::Unavailable),
        Dialog::Cancelled=>Dialog::Cancelled,Dialog::Unavailable=>Dialog::Unavailable,
    }
}
pub fn edit_trigger_message(owner:isize,choices:&[(String,String)])->Dialog<(String,String)>{
    if choices.is_empty(){return Dialog::Unavailable;}
    let mut f=Form{title:"Wybierz komunikat wyzwalacza".into(),w:320,h:82,controls:vec![]};
    f.label([8,8,304,10],"Wybierz akcję OpenTzara do edycji:");
    let labels=choices.iter().map(|(name,msg)|format!("{name}: {}",msg.chars().take(60).collect::<String>())).collect();
    f.add(5200,[8,22,304,130],"",Kind::Combo(labels,0));
    f.buttons([202,60,50,14],[262,60,50,14]);
    let index=match show(owner,f){
        Dialog::Accepted(v) if v.len()==1=>v[0]as usize,
        Dialog::Cancelled=>return Dialog::Cancelled,
        _=>return Dialog::Unavailable,
    };
    let Some((name,old))=choices.get(index)else{return Dialog::Unavailable;};
    let mut f=Form{title:"Edytuj komunikat wyzwalacza".into(),w:320,h:98,controls:vec![]};
    f.label([8,8,304,10],name);
    f.label([8,22,304,10],"Treść komunikatu (1–500 znaków):");
    f.add(5201,[8,36,304,14],"",Kind::Text(old.clone()));
    f.buttons([202,76,50,14],[262,76,50,14]);
    match show(owner,f){
        Dialog::Accepted(v)=>{
            if v.is_empty()||v.len()!=1+v[0]as usize{return Dialog::Unavailable;}
            let units=v[1..].iter().map(|&u|u as u16).collect::<Vec<_>>();
            let Ok(message)=String::from_utf16(&units)else{return Dialog::Unavailable;};
            match validate_message(&message){Ok(m)=>Dialog::Accepted((name.clone(),m.to_owned())),Err(_)=>Dialog::Unavailable}
        }
        Dialog::Cancelled=>Dialog::Cancelled,
        _=>Dialog::Unavailable,
    }
}
pub fn edit_trigger_timer(owner:isize,choices:&[(String,u32)])->Dialog<(String,u32)>{
    if choices.is_empty(){return Dialog::Unavailable;}
    let mut f=Form{title:"Wybierz wyzwalacz czasowy".into(),w:320,h:82,controls:vec![]};
    f.label([8,8,304,10],"Wybierz regułę:");
    let labels=choices.iter().map(|(name,seconds)|format!("{name}: {seconds} s")).collect();
    f.add(5400,[8,22,304,130],"",Kind::Combo(labels,0));
    f.buttons([202,60,50,14],[262,60,50,14]);
    let index=match show(owner,f){
        Dialog::Accepted(v) if v.len()==1=>v[0]as usize,
        Dialog::Cancelled=>return Dialog::Cancelled,
        _=>return Dialog::Unavailable,
    };
    let Some((name,old))=choices.get(index)else{return Dialog::Unavailable;};
    let mut f=Form{title:"Edytuj czas wyzwalacza".into(),w:320,h:98,controls:vec![]};
    f.label([8,8,304,10],name);
    f.label([8,22,304,10],"Czas od startu (sekundy, 1–86400):");
    f.add(5401,[8,36,100,14],"",Kind::Bounded(*old,MAX_DELAY_SECONDS));
    f.buttons([202,76,50,14],[262,76,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if v.len()==1&&(1..=MAX_DELAY_SECONDS).contains(&v[0])=>Dialog::Accepted((name.clone(),v[0])),
        Dialog::Cancelled=>Dialog::Cancelled,
        _=>Dialog::Unavailable,
    }
}
pub fn edit_trigger_spawn(owner:isize,choices:&[(String,TriggerAction)],players:&[(u8,String)],units:&[(u8,u16,String)],side:u16,picked:Option<[u16;4]>)->Dialog<(String,TriggerAction)>{
    let available=choices.iter().filter(|(_,action)|match action{
        TriggerAction::Spawn{class,owner,nation,rect,..}=>units.iter().any(|(n,c,_)|n==nation&&c==class)&&players.iter().any(|(id,_)|id==owner)&&rect.iter().all(|&v|v<side),
        _=>false,
    }).collect::<Vec<_>>();
    if available.is_empty(){return Dialog::Unavailable;}
    let mut f=Form{title:"Wybierz posiłki".into(),w:320,h:82,controls:vec![]};
    f.label([8,8,304,10],"Wybierz wyzwalacz do edycji:");
    let labels=available.iter().map(|(name,action)|{
        if let TriggerAction::Spawn{class,count,owner,nation,..}=action{
            let label=units.iter().find(|(n,c,_)|n==nation&&c==class).map(|(_,_,s)|s.as_str()).unwrap_or("?");
            format!("{name}: {count} × {label}, G{owner}")
        }else{name.clone()}
    }).collect();
    f.add(5600,[8,22,304,130],"",Kind::Combo(labels,0));
    f.buttons([202,60,50,14],[262,60,50,14]);
    let index=match show(owner,f){
        Dialog::Accepted(v) if v.len()==1=>v[0]as usize,
        Dialog::Cancelled=>return Dialog::Cancelled,
        _=>return Dialog::Unavailable,
    };
    let Some((name,action))=available.get(index).copied()else{return Dialog::Unavailable;};
    match show(owner,spawn_form(players,units,side,Some(action),picked)){
        Dialog::Accepted(values)=>spawn_values(&values,players,units,side).map_or(Dialog::Unavailable,|a|Dialog::Accepted((name.clone(),a))),
        Dialog::Cancelled=>Dialog::Cancelled,
        Dialog::Unavailable=>Dialog::Unavailable,
    }
}
pub fn remove_trigger(owner:isize,choices:&[(String,String)])->Dialog<String>{
    if choices.is_empty(){return Dialog::Unavailable;}
    let mut f=Form{title:"Usuń wyzwalacz".into(),w:320,h:110,controls:vec![]};
    f.label([8,8,304,10],"Wybierz regułę do usunięcia:");
    let labels=choices.iter().map(|(name,label)|format!("{name}: {label}")).collect();
    f.add(5300,[8,22,304,130],"",Kind::Combo(labels,0));
    f.label([8,44,304,25],"OK usuwa regułę, jej własne akcje oraz zdarzenie. Można cofnąć zmianę.");
    f.buttons([202,88,50,14],[262,88,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if v.len()==1=>choices.get(v[0]as usize).map_or(Dialog::Unavailable,|(name,_)|Dialog::Accepted(name.clone())),
        Dialog::Cancelled=>Dialog::Cancelled,
        _=>Dialog::Unavailable,
    }
}
// Native campaign forms use the same validated WCM model as the engine.
use retzar::world::editor_catalog::campaign::{Draft,MAX_BYTES};
use std::path::{Path,PathBuf};
fn campaign_text(owner:isize,title:&str,label:&str,old:&str,multi:bool)->Dialog<String>{
    let mut f=Form{title:title.into(),w:360,h:if multi{176}else{106},controls:vec![]};
    f.label([8,8,344,28],label);
    f.add(6100,[8,40,344,if multi{104}else{14}],"",if multi{Kind::MultiText(old.into())}else{Kind::Text(old.into())});
    let bottom=f.h-22;
    f.buttons([242,bottom,50,14],[302,bottom,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if !v.is_empty()&&v.len()==1+v[0]as usize=>{
            String::from_utf16(&v[1..].iter().map(|&u|u as u16).collect::<Vec<_>>()).map_or(Dialog::Unavailable,Dialog::Accepted)
        }
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
fn story_form(media:&[Vec<String>;3])->Form{
    let mut f=Form{title:"Narracja scenariusza".into(),w:390,h:224,controls:vec![]};
    for (i,(label,list)) in ["Obraz BMP:","Głos WAV:","Muzyka MIDI:"].into_iter().zip(media).enumerate(){
        let y=10+i as i16*23;
        f.label([8,y+2,112,12],label);
        f.add(6900+i as u16,[122,y,260,120],"",Kind::Combo(list.iter().map(|n|if n.is_empty(){"Brak".into()}else{n.clone()}).collect(),0));
    }
    f.label([8,82,112,12],"Czas (sekundy):");f.add(6903,[122,80,100,14],"",Kind::Bounded(10,MAX_DELAY_SECONDS));
    f.label([8,105,112,12],"Zamykanie:");f.add(6904,[122,103,260,60],"",Kind::Combo(vec!["Ręczne".into(),"Po upływie czasu".into()],0));
    f.label([8,128,374,12],"Tekst (do 500 znaków):");
    f.add(6905,[8,142,374,52],"",Kind::MultiText("".into()));
    f.buttons([262,202,50,14],[322,202,50,14]);f
}
fn story_dialog(owner:isize,media:&[Vec<String>;3])->Dialog<TriggerAction>{
    match show(owner,story_form(media)){
        Dialog::Accepted(v) if v.len()>=6&&v.len()==6+v[5]as usize&&v[3]<=MAX_DELAY_SECONDS&&v[4]<=1=>{
            let Some(image)=media[0].get(v[0]as usize)else{return Dialog::Unavailable;};
            let Some(sound)=media[1].get(v[1]as usize)else{return Dialog::Unavailable;};
            let Some(music)=media[2].get(v[2]as usize)else{return Dialog::Unavailable;};
            let Ok(message)=String::from_utf16(&v[6..].iter().map(|&u|u as u16).collect::<Vec<_>>())else{return Dialog::Unavailable;};
            if validate_message(&message).is_err()||v[4]==1&&v[3]==0{return Dialog::Unavailable;}
            Dialog::Accepted(TriggerAction::Story{message,image:image.clone(),sound:sound.clone(),music:music.clone(),seconds:v[3],close:v[4]!=0})
        }
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
/// Edit a phrase by stable ID. A link to several later phrases creates
/// a native choice; an empty set ends the conversation.
pub fn edit_conversation(owner:isize,talks:&[retzar::dialogue::Conversation],speakers:&[(u16,String)])->Dialog<(String,u16,retzar::world::editor_catalog::conversations::PhraseEdit)>{
    use retzar::world::editor_catalog::conversations::PhraseEdit;
    let talk=match campaign_combo(owner,"Edytuj rozmowę","Wybierz rozmowę:",talks.iter().map(|t|t.name.clone()).collect()){
        Dialog::Accepted(i)=>match talks.get(i){Some(t)=>t,None=>return Dialog::Unavailable},
        Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
    };
    let p=match campaign_combo(owner,"Edytuj wypowiedź","Wybierz frazę:",talk.phrases.iter().map(|p|format!("#{}: {}",p.index,p.text.chars().take(70).collect::<String>())).collect()){
        Dialog::Accepted(i)=>match talk.phrases.get(i){Some(p)=>p,None=>return Dialog::Unavailable},
        Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
    };
    let op=match campaign_combo(owner,"Edycja frazy","Co zmienić?",vec!["Treść wypowiedzi".into(),"Rozmówcę".into(),"Dalsze frazy / odpowiedzi".into()]){
        Dialog::Accepted(i)=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
    };
    let change=match op{
        0=>match campaign_text(owner,"Treść wypowiedzi","Tekst (do 500 znaków):",&p.text,true){
            Dialog::Accepted(v) if validate_message(&v).is_ok()=>PhraseEdit::Text(v.trim().replace("\r\n","\n")),
            Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
        },
        1=>match campaign_combo(owner,"Rozmówca","Wybierz jednostkę:",speakers.iter().map(|(_,label)|label.clone()).collect()){
            Dialog::Accepted(i)=>match speakers.get(i){Some((id,_))=>PhraseEdit::Speaker(*id),None=>return Dialog::Unavailable},
            Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
        },
        2=>{
            let mut candidates=talk.phrases.iter().filter(|n|n.index>p.index).collect::<Vec<_>>();
            candidates.sort_by_key(|n|n.index);
            let mut links=Vec::new();
            loop{
                let mut labels=vec![if links.is_empty(){"Zakończ rozmowę po tej frazie".into()}else{"Zatwierdź wybrane odpowiedzi".into()}];
                labels.extend(candidates.iter().map(|n|format!("#{}: {}",n.index,n.text.chars().take(64).collect::<String>())));
                let choice=match campaign_combo(owner,"Rozgałęzienie",&format!("Wybrane: {:?}. Dodaj kolejną frazę (maks. 8) lub zatwierdź.",links),labels){
                    Dialog::Accepted(i)=>i,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
                };
                if choice==0{break;}
                if choice>candidates.len()||links.len()>=8{return Dialog::Unavailable;}
                links.push(candidates.remove(choice-1).index);
                if links.len()==8{break;}
            }
            PhraseEdit::Links(links)
        }
        _=>return Dialog::Unavailable
    };
    Dialog::Accepted((talk.name.clone(),p.index,change))
}
pub fn create_conversation(owner:isize,speakers:&[(u16,String)])->Dialog<(String,Vec<retzar::world::editor_catalog::conversations::Line>)>{
    use retzar::world::editor_catalog::{conversations::Line,triggers::valid_conversation_name};
    if speakers.len()<2{return Dialog::Unavailable;}
    let name=match campaign_text(owner,"Nowa rozmowa","Nazwa rozmowy (ASCII, maks. 31 znaków):","ot_talk_1",false){
        Dialog::Accepted(name) if valid_conversation_name(&name)=>name,
        Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
    };
    let count=match campaign_combo(owner,"Nowa rozmowa","Ile wypowiedzi?",(2..=32).map(|n|n.to_string()).collect()){
        Dialog::Accepted(n) if n<31=>n+2,Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
    };
    let mut lines=Vec::new();
    for i in 0..count{
        let speaker=match campaign_combo(owner,"Rozmowa",&format!("Wypowiedź {} z {count} – wybierz rozmówcę:",i+1),speakers.iter().map(|(_,label)|label.clone()).collect()){
            Dialog::Accepted(n)=>match speakers.get(n){Some((id,_))=>*id,None=>return Dialog::Unavailable},
            Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
        };
        let text=match campaign_text(owner,"Treść wypowiedzi","Tekst rozmówcy (do 500 znaków):","",true){
            Dialog::Accepted(text) if validate_message(&text).is_ok()=>text.trim().replace("\r\n","\n"),
            Dialog::Cancelled=>return Dialog::Cancelled,_=>return Dialog::Unavailable
        };
        lines.push(Line{speaker,text});
    }
    Dialog::Accepted((name,lines))
}
fn campaign_combo(owner:isize,title:&str,label:&str,choices:Vec<String>)->Dialog<usize>{
    if choices.is_empty(){return Dialog::Unavailable;}
    let mut f=Form{title:title.into(),w:360,h:82,controls:vec![]};
    f.label([8,8,344,10],label);
    f.add(6200,[8,22,344,130],"",Kind::Combo(choices,0));
    f.buttons([242,60,50,14],[302,60,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if v.len()==1=>Dialog::Accepted(v[0]as usize),
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum CampaignOp{Import,Open,Save,New,Description,Export,Remove,Start,Up,Down,MissionDescription,Link,Details,HeroReport}
fn campaign_form(d:&Draft,index:usize)->(Form,Vec<CampaignOp>){
    let mut f=Form{title:"Edytor kampanii OpenTzar".into(),w:396,h:254,controls:vec![]};
    f.label([8,8,380,14],"Misje WCM – zaznaczenie START określa dostępność od początku");
    let list=if d.missions.is_empty(){vec!["Brak misji".into()]}else{d.missions.iter().enumerate().map(|(i,m)|format!("{:02}. {}{}",i+1,if m.start{"[START] "}else{""},m.name)).collect()};
    f.add(6300,[8,25,380,140],"",Kind::Combo(list,index.min(d.missions.len().saturating_sub(1))));
    let mut report=format!("{}\r\n\r\nMisje: {}\r\n",d.description,d.missions.len());
    for (i,m) in d.missions.iter().enumerate(){report.push_str(&format!("{:02}. {} {}\r\n",i+1,if m.start{"[START]"}else{""},m.name));}
    f.add(6301,[8,51,380,132],"",Kind::ReadOnly(report));
    f.label([8,192,60,10],"Operacja:");
    let mut choices=vec![("Importuj WMP",CampaignOp::Import),("Otwórz WCM",CampaignOp::Open),("Zapisz kopię WCM",CampaignOp::Save),("Nowa kampania",CampaignOp::New),("Opis kampanii",CampaignOp::Description)];
    if !d.missions.is_empty(){choices.extend([
        ("Eksportuj zaznaczoną mapę",CampaignOp::Export),("Usuń zaznaczoną misję",CampaignOp::Remove),
        ("Przełącz misję startową",CampaignOp::Start),("Przesuń pozycję w górę",CampaignOp::Up),("Przesuń pozycję w dół",CampaignOp::Down),
        ("Tytuł i opis misji",CampaignOp::MissionDescription),("Połącz zwycięstwo z następną mapą",CampaignOp::Link),("Szczegóły i przejścia",CampaignOp::Details),("Kontrola bohaterów kampanii",CampaignOp::HeroReport),
    ]);}
    f.add(6302,[72,189,316,150],"",Kind::Combo(choices.iter().map(|(s,_)|(*s).into()).collect(),0));
    f.buttons([278,232,50,14],[338,232,50,14]);
    (f,choices.into_iter().map(|(_,op)|op).collect())
}
fn campaign_file(owner:isize,folder:&Path,save:bool,wcm:bool)->retzar::Result<Option<PathBuf>>{
    let folder=folder.to_path_buf();
    std::thread::spawn(move||if wcm{super::file_dialog::choose_campaign(save,Some(&folder),owner)}else{super::file_dialog::choose(save,Some(&folder),owner)})
        .join().map_err(|_|std::io::Error::other("Błąd okna wyboru pliku"))?
}
fn require_extension(path:&Path,ext:&str)->retzar::Result<()>{
    if !path.extension().is_some_and(|e|e.eq_ignore_ascii_case(ext)){return Err(format!("Wymagany plik .{ext}").into());}
    Ok(())
}
pub fn campaign_editor(owner:isize,folder:&Path)->retzar::Result<()>{
    let mut d=Draft::default();let mut index=0usize;let mut dirty=false;
    let mut folder=folder.to_path_buf();
    loop{
        let (form,ops)=campaign_form(&d,index);
        let (i,op)=match show(owner,form){
            Dialog::Accepted(v) if v.len()==2=>{let Some(&op)=ops.get(v[1]as usize)else{return Err("Nieznana operacja".into());};(v[0]as usize,op)}
            Dialog::Cancelled=>{if !dirty||super::file_dialog::confirm(owner,"Zamknąć edytor kampanii bez zapisania zmian?"){return Ok(());}else{continue;}}
            _=>return Err("Natywne okno edytora kampanii niedostępne".into()),
        };
        index=i;
        let result=(||->retzar::Result<()>{
            match op{
                CampaignOp::Import=>{
                    let Some(path)=campaign_file(owner,&folder,false,false)? else{return Ok(());};
                    require_extension(&path,"wmp")?;
                    if std::fs::metadata(&path)?.len()>MAX_BYTES as u64{return Err("Mapa przekracza limit edytora".into());}
                    let name=path.file_stem().and_then(|s|s.to_str()).ok_or("Nieprawidłowa nazwa pliku")?;
                    d.import(name,std::fs::read(&path)?)?;dirty=true;index=d.missions.len()-1;
                    if let Some(p)=path.parent(){folder=p.to_path_buf();}
                }
                CampaignOp::Open=>{
                    if dirty&&!super::file_dialog::confirm(owner,"Odrzucić niezapisane zmiany kampanii?"){return Ok(());}
                    let Some(path)=campaign_file(owner,&folder,false,true)? else{return Ok(());};
                    require_extension(&path,"wcm")?;
                    let next=Draft::open_file(&path)?;d=next;index=0;dirty=false;
                    if let Some(p)=path.parent(){folder=p.to_path_buf();}
                }
                CampaignOp::Save=>{
                    d.validate()?;
                    let Some(path)=campaign_file(owner,&folder,true,true)? else{return Ok(());};
                    require_extension(&path,"wcm")?;d.save_as(&path)?;dirty=false;
                    if let Some(p)=path.parent(){folder=p.to_path_buf();}
                    super::file_dialog::info(owner,&format!("Zapisano kampanię: {}",path.display()));
                }
                CampaignOp::New=>{
                    if !dirty||super::file_dialog::confirm(owner,"Odrzucić niezapisane zmiany kampanii?"){d=Draft::default();index=0;dirty=false;}
                }
                CampaignOp::Description=>{
                    if let Dialog::Accepted(text)=campaign_text(owner,"Opis kampanii","Pierwsza linia jest tytułem kampanii. Maksymalnie 500 znaków.",&d.description,true){
                        d.description=text;dirty=true;
                    }
                }
                CampaignOp::Export=>{
                    let Some(m)=d.missions.get(index)else{return Err("Brak misji".into());};
                    let Some(path)=campaign_file(owner,&folder,true,false)? else{return Ok(());};
                    require_extension(&path,"wmp")?;m.export(&path)?;
                    super::file_dialog::info(owner,&format!("Wyeksportowano: {}",path.display()));
                }
                CampaignOp::Remove=>{
                    if index<d.missions.len()&&super::file_dialog::confirm(owner,"Usunąć misję z kampanii? Oryginalny plik WMP pozostanie nietknięty."){
                        d.missions.remove(index);index=index.min(d.missions.len().saturating_sub(1));dirty=true;
                    }
                }
                CampaignOp::Start=>{
                    let m=d.missions.get_mut(index).ok_or("Brak misji")?;m.start=!m.start;dirty=true;
                }
                CampaignOp::Up=>{
                    if index>0{d.move_mission(index,index-1)?;index-=1;dirty=true;}
                }
                CampaignOp::Down=>{
                    if index+1<d.missions.len(){d.move_mission(index,index+1)?;index+=1;dirty=true;}
                }
                CampaignOp::MissionDescription=>{
                    let m=d.missions.get_mut(index).ok_or("Brak misji")?;
                    let (title,description,_,_)=m.details()?;
                    let Dialog::Accepted(title)=campaign_text(owner,"Tytuł misji","Tytuł: 1–63 znaków w kodowaniu Tzara.",&title,false)else{return Ok(());};
                    let Dialog::Accepted(description)=campaign_text(owner,"Opis misji","Opis misji do 500 znaków.",&description,true)else{return Ok(());};
                    m.set_description(&title,&description)?;dirty=true;
                }
                CampaignOp::Link=>{
                    let choices=d.victory_choices(index)?;
                    if choices.is_empty(){return Err("Dodaj w edytorze map wyzwalacz zwycięstwa lokalnego gracza. Potem zaimportuj mapę do kampanii.".into());}
                    let Dialog::Accepted(choice)=campaign_combo(owner,"Reguła przejścia","Wybierz istniejącą regułę zwycięstwa:",choices.iter().map(|(id,label)|format!("{id}: {label}")).collect())else{return Ok(());};
                    let targets=d.missions.iter().enumerate().filter(|(i,_)|*i!=index).map(|(i,m)|(i,m.name.clone())).collect::<Vec<_>>();
                    let Dialog::Accepted(target)=campaign_combo(owner,"Następna misja","Wybierz mapę docelową:",targets.iter().map(|(_,name)|name.clone()).collect())else{return Ok(());};
                    let rule=&choices.get(choice).ok_or("Brak reguły")?.0;
                    let target=targets.get(target).ok_or("Brak celu")?.0;
                    if super::file_dialog::confirm(owner,"Zamienić wybraną akcję zwycięstwa na przejście do następnej misji? Zmiana dotyczy tylko kopii mapy w kampanii."){
                        d.link_victory(index,rule,target)?;dirty=true;
                    }
                }
                CampaignOp::HeroReport=>{
                    let report=d.hero_report()?;
                    script_inspector(owner,&report);
                }
                CampaignOp::Details=>{
                    let m=d.missions.get(index).ok_or("Brak misji")?;
                    let (title,description,side,links)=m.details()?;
                    let mut text=format!("{}\n{}\n{} × {}\n{}\n\nPrzejścia:\n{}",m.name,title,side,side,description,links.join("\n"));
                    text.push_str(&format!("\n\nWalidacja kampanii: {}",d.validate().err().map(|e|e.to_string()).unwrap_or("OK".into())));
                    super::file_dialog::info(owner,&text);
                }
            }
            Ok(())
        })();
        if let Err(e)=result{super::file_dialog::error(owner,&e.to_string());}
    }
}

// Standard DLGTEMPLATE, serialized into DWORD-aligned storage.
fn template(form:&Form)->Vec<u32>{
    fn word(b:&mut Vec<u8>,n:u16){b.extend(n.to_le_bytes());}
    fn dword(b:&mut Vec<u8>,n:u32){b.extend(n.to_le_bytes());}
    fn text(b:&mut Vec<u8>,s:&str){for c in s.encode_utf16().chain([0]){word(b,c);}}
    fn align(b:&mut Vec<u8>){while b.len()%4!=0{b.push(0);}}
    let mut b=Vec::new();
    dword(&mut b,0x80c800c0); // popup, caption, system menu, DS_MODALFRAME, DS_SETFONT
    dword(&mut b,0);word(&mut b,form.controls.len()as u16);
    for v in [0,0,form.w,form.h]{word(&mut b,v as u16);}
    word(&mut b,0);word(&mut b,0);text(&mut b,&form.title);
    word(&mut b,8);text(&mut b,"MS Sans Serif");
    for c in &form.controls{
        align(&mut b);
        let (style,class)=match &c.kind{
            Kind::Label=>(0x50000000,0x82),
            Kind::Disabled=>(0x58000000,0x80),
            Kind::Button=>(0x50010000|u32::from(c.id==1),0x80),
            Kind::Combo(..)=>(0x50210003,0x85), // dropdown list
            Kind::MultiText(..)=>(0x50a11044,0x81), // multiline text with vertical scroll
            Kind::Text(..)=>(0x50810080,0x81), // editable single-line text
            Kind::ReadOnly(..)=>(0x50b11044,0x81), // read-only multiline edit with both scrollbars
            Kind::Number(..)|Kind::Bounded(..)=>(0x50812080,0x81), // bordered numeric edit
        };
        dword(&mut b,style);dword(&mut b,0);
        for v in [c.x,c.y,c.w,c.h]{word(&mut b,v as u16);}
        word(&mut b,c.id);word(&mut b,0xffff);word(&mut b,class);
        text(&mut b,&c.label);word(&mut b,0);
    }
    align(&mut b);b.chunks_exact(4).map(|p|u32::from_le_bytes(p.try_into().unwrap())).collect()
}
#[cfg(not(windows))]
fn show(_:isize,_:Form)->Dialog<Vec<u32>>{Dialog::Unavailable}
#[cfg(windows)]
fn show(owner:isize,form:Form)->Dialog<Vec<u32>>{
    use std::{ffi::c_void,ptr::null_mut};
    type H=*mut c_void;
    type Proc=unsafe extern "system" fn(H,u32,usize,isize)->isize;
    #[link(name="user32")]
    unsafe extern "system"{
        fn DialogBoxIndirectParamW(instance:H,template:*const c_void,parent:H,proc:Proc,param:isize)->isize;
        fn EndDialog(dialog:H,result:isize)->i32;
        fn SetWindowLongPtrW(hwnd:H,index:i32,value:isize)->isize;
        fn GetWindowLongPtrW(hwnd:H,index:i32)->isize;
        fn SendDlgItemMessageW(hwnd:H,id:i32,msg:u32,w:usize,l:isize)->isize;
        fn SetDlgItemTextW(hwnd:H,id:i32,text:*const u16)->i32;
        fn GetDlgItemTextW(hwnd:H,id:i32,text:*mut u16,max:i32)->u32;
        fn GetDlgItem(hwnd:H,id:i32)->H;
        fn SetFocus(hwnd:H)->H;
        fn MessageBoxW(hwnd:H,text:*const u16,title:*const u16,style:u32)->i32;
    }
    #[link(name="kernel32")]
    unsafe extern "system"{fn GetModuleHandleW(name:*const u16)->H;}
    struct State{form:Form,result:Option<Vec<u32>>}
    fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
    unsafe extern "system" fn procedure(hwnd:H,msg:u32,w:usize,l:isize)->isize{
        unsafe{
            if msg==0x110{
                SetWindowLongPtrW(hwnd,-21,l);
                let state=&mut *(l as *mut State);
                for c in &state.form.controls{
                    match &c.kind{
                        Kind::Combo(list,index)=>{
                            for label in list{let s=wide(label);if SendDlgItemMessageW(hwnd,c.id as i32,0x143,0,s.as_ptr()as isize)<0{EndDialog(hwnd,-2);return 1;}}
                            if SendDlgItemMessageW(hwnd,c.id as i32,0x14e,*index,0)<0{EndDialog(hwnd,-2);return 1;}
                        }
                        Kind::Text(text)|Kind::MultiText(text)=>{
                            SendDlgItemMessageW(hwnd,c.id as i32,0xc5,500,0);
                            if SetDlgItemTextW(hwnd,c.id as i32,wide(text).as_ptr())==0{EndDialog(hwnd,-2);return 1;}
                        }
                        Kind::ReadOnly(text)=>{if SetDlgItemTextW(hwnd,c.id as i32,wide(text).as_ptr())==0{EndDialog(hwnd,-2);return 1;}}
                        Kind::Number(n)|Kind::Bounded(n,_)=>{SendDlgItemMessageW(hwnd,c.id as i32,0xc5,10,0);if SetDlgItemTextW(hwnd,c.id as i32,wide(&n.to_string()).as_ptr())==0{EndDialog(hwnd,-2);return 1;}}
                        _=>{}
                    }
                }
                return 1;
            }
            if msg==0x10{EndDialog(hwnd,2);return 1;}
            if msg!=0x111{return 0;}
            let command=(w&0xffff)as u16;
            if command==2{EndDialog(hwnd,2);return 1;}
            if command!=1{return 0;}
            let ptr=GetWindowLongPtrW(hwnd,-21)as *mut State;
            if ptr.is_null(){EndDialog(hwnd,-2);return 1;}
            let state=&mut *ptr;let mut result=Vec::new();
            for c in &state.form.controls{
                if matches!(&c.kind,Kind::Text(..)|Kind::MultiText(..)){
                    let mut buf=[0u16;501];
                    let n=GetDlgItemTextW(hwnd,c.id as i32,buf.as_mut_ptr(),buf.len()as i32)as usize;
                    result.push(n as u32);result.extend(buf[..n].iter().map(|&v|v as u32));
                    continue;
                }
                let value=match &c.kind{
                    Kind::Combo(list,_)=>{let i=SendDlgItemMessageW(hwnd,c.id as i32,0x147,0,0);if i>=0&&(i as usize)<list.len(){Some(i as u32)}else{None}},
                    Kind::Number(_)|Kind::Bounded(..)=>{let max=match &c.kind{Kind::Bounded(_,m)=>*m,_=>1_000_000_000};let mut buf=[0u16;16];let n=GetDlgItemTextW(hwnd,c.id as i32,buf.as_mut_ptr(),buf.len()as i32)as usize;String::from_utf16_lossy(&buf[..n]).parse::<u32>().ok().filter(|n|*n<=max)},
                    _=>continue,
                };
                let Some(value)=value else{
                    MessageBoxW(hwnd,wide("Wpisz prawidłową wartość z zakresu podanego w oknie.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,c.id as i32));return 1;
                };
                result.push(value);
            }
            if state.form.controls.iter().any(|c|c.id==5102){
                if let Some(error)=wave_form_error(&state.form,&result){
                    MessageBoxW(hwnd,wide(error).as_ptr(),wide("OpenTzar – cykliczne posiłki").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5103));return 1;
                }
                if result.get(0)==Some(&1)&&result.get(2).is_none_or(|n|*n==0||*n>MAX_DELAY_SECONDS){
                    MessageBoxW(hwnd,wide("Czas musi wynosić 1–86400 sekund.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5103));return 1;
                }
                let mut values=result.clone();if values.len()>=3{values.remove(2);}
                if quest_text_selected(&state.form,&result)&&values.len()>1{values[1]=0;}
                if let Some(error)=trigger_message_error(&values){
                    MessageBoxW(hwnd,wide(&error).as_ptr(),wide("OpenTzar – komunikat wyzwalacza").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5102));return 1;
                }
            }
            if state.form.controls.iter().any(|c|c.id==5201){
                let mut values=vec![0,0];values.extend(&result);
                if let Some(error)=trigger_message_error(&values){
                    MessageBoxW(hwnd,wide(&error).as_ptr(),wide("OpenTzar – komunikat wyzwalacza").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5201));return 1;
                }
            }
            if state.form.controls.iter().any(|c|c.id==5401)&&result.first()==Some(&0){
                MessageBoxW(hwnd,wide("Czas musi wynosić 1–86400 sekund.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                SetFocus(GetDlgItem(hwnd,5401));return 1;
            }
            if state.form.controls.iter().any(|c|c.id==6000)&&result.len()==3&&result[0]==result[1]{
                MessageBoxW(hwnd,wide("Wybierz dwa różne królestwa.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                SetFocus(GetDlgItem(hwnd,6001));return 1;
            }
            if state.form.controls.iter().any(|c|c.id==5700){
                if result.len()!=4{EndDialog(hwnd,-2);return 1;}
                if result[0]>result[2]||result[1]>result[3]{
                    MessageBoxW(hwnd,wide("X1 i Y1 nie mogą przekraczać X2 i Y2.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5700));return 1;
                }
            }
            if state.form.controls.iter().any(|c|c.id==5500){
                if result.len()!=7{EndDialog(hwnd,-2);return 1;}
                if result[2]==0{
                    MessageBoxW(hwnd,wide("Liczba jednostek musi wynosić 1–1000.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5502));return 1;
                }
                if result[3]>result[5]||result[4]>result[6]{
                    MessageBoxW(hwnd,wide("X1 i Y1 nie mogą przekraczać X2 i Y2.").as_ptr(),wide("OpenTzar").as_ptr(),0x30);
                    SetFocus(GetDlgItem(hwnd,5503));return 1;
                }
            }
            state.result=Some(result);EndDialog(hwnd,1);1
        }
    }
    if owner==0{return Dialog::Unavailable;}
    let words=template(&form);let mut state=State{form,result:None};
    let result=unsafe{DialogBoxIndirectParamW(GetModuleHandleW(null_mut()),words.as_ptr().cast(),owner as H,procedure,&mut state as *mut _ as isize)};
    match result{1=>state.result.map_or(Dialog::Unavailable,Dialog::Accepted),2=>Dialog::Cancelled,_=>Dialog::Unavailable}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_native_dialog_layout_and_resource_order(){
        let form=new_form(&[64,128],&["grass".into()],1,0);
        assert_eq!((form.w,form.h),(249,166));
        let words=template(&form);
        assert_eq!(words[0],0x80c800c0);
        assert_eq!(words[2]&0xffff,form.controls.len()as u32);
        let mut rows=[[0;4];8];rows[0]=[11,22,33,44];
        let f=resource_form(&rows);
        let values:Vec<_>=f.controls.iter().filter_map(|c|match &c.kind{Kind::Number(n)=>Some(*n),_=>None}).collect();
        assert_eq!(&values[..4],&[33,44,11,22]);
        assert_eq!(values.len(),32);
        assert_eq!((f.w,f.h),(432,242));
        assert!(f.controls.iter().all(|c|c.x>=0&&c.y>=0&&c.x+c.w<=f.w&&c.y+c.h<=f.h));
        assert!(!template(&f).is_empty());
    }
}

#[cfg(test)]
mod object_dialog_tests{
    use super::*;
    #[test]
    fn editor_object_stats_dialog_bounds(){
        let stats=ObjectStats{hp:0,max_hp:150,attack:30,defense:10,sight:255,mana:0,max_mana:0};
        let f=stats_form("Woj",1,2,stats);
        let fields:Vec<_>=f.controls.iter().filter_map(|c|match &c.kind{Kind::Bounded(v,m)=>Some((*v,*m)),_=>None}).collect();
        assert_eq!(fields,vec![(0,65535),(150,65535),(30,65535),(10,65535),(255,255),(0,65535),(0,65535)]);
        assert!(f.controls.iter().all(|c|c.x>=0&&c.y>=0&&c.x+c.w<=f.w&&c.y+c.h<=f.h));
        assert!(!template(&f).is_empty());
    }
}

#[cfg(test)]
mod scenario_dialog_tests{
    use super::*;
    #[test]
    fn editor_scenario_dialog_fields(){
        let f=scenario_form(ScenarioSettings{no_fog:true,explored:false,population:300});
        assert_eq!(f.controls.iter().filter(|c|matches!(c.kind,Kind::Combo(..))).count(),2);
        assert!(f.controls.iter().any(|c|matches!(c.kind,Kind::Bounded(300,65535))));
        assert!(f.controls.iter().all(|c|c.x>=0&&c.y>=0&&c.x+c.w<=f.w&&c.y+c.h<=f.h));
        assert!(!template(&f).is_empty());
    }
}

#[cfg(test)]
mod trigger_dialog_tests{
    use super::*;
    #[test]
    fn editor_trigger_dialog_message_validation(){
        assert!(trigger_message_error(&[0,0,0]).is_some());
        assert!(trigger_message_error(&[0,0,1,32]).is_some());
        assert!(trigger_message_error(&[0,0,1,0xd800]).is_some());
        assert!(trigger_message_error(&[0,0,2,65]).is_some());
        assert!(trigger_message_error(&[0,0,1,65]).is_none());
        assert!(trigger_message_error(&[0,1,0]).is_none());
        assert!(trigger_message_error(&[1,2,0]).is_none());
    }
    #[test]
    fn editor_trigger_spawn_dialog(){
        let players=vec![(2,"Gracz".into())];
        let units=vec![(4,3,"Słowianie: jednostka".into())];
        assert_eq!(spawn_values(&[0,0,5,0,1,62,63],&players,&units,64),Some(TriggerAction::Spawn{class:3,count:5,owner:2,nation:4,rect:[0,1,62,63]}));
        for v in [[0,0,0,0,1,62,63],[0,0,5,0,1,64,63],[0,0,5,62,1,0,63],[1,0,5,0,1,62,63]]{
            assert!(spawn_values(&v,&players,&units,64).is_none());
        }
        assert!(!template(&spawn_form(&players,&units,64,None,None)).is_empty());
        let old=TriggerAction::Spawn{class:3,count:12,owner:2,nation:4,rect:[1,2,20,30]};
        let f=spawn_form(&players,&units,64,Some(&old),None);
        let vals=f.controls.iter().filter_map(|c|match &c.kind{Kind::Bounded(n,_)=>Some(*n),_=>None}).collect::<Vec<_>>();
        assert_eq!(vals,[12,1,2,20,30]);
        let picked=spawn_form(&players,&units,64,Some(&old),Some([5,6,40,41]));
        let vals=picked.controls.iter().filter_map(|c|match &c.kind{Kind::Bounded(n,_)=>Some(*n),_=>None}).collect::<Vec<_>>();
        assert_eq!(vals,[12,5,6,40,41]);
    }
    #[test]
    fn editor_trigger_status_dialog(){
        let players=vec![(2,"Gracz".into())];
        assert_eq!(status_values(&[0,1,0],&players),Some(TriggerAction::Status{kingdom:2,cannot_win:true,cannot_lose:false}));
        assert!(status_values(&[0,2,0],&players).is_none());
        assert!(!template(&status_form(&players)).is_empty());
    }
    #[test]
    fn editor_hero_identity_dialog(){
        let small=vec![String::new(),"userweles.bmp".into()];let large=vec![String::new()];
        let old=Identity{name:"Weles".into(),subtitle:"Strażnik".into(),portrait:small[1].clone(),portrait_large:String::new()};
        assert!(!template(&identity_form(1,&old,&small,&large)).is_empty());
        let mut v=vec![];
        for name in [&old.name,&old.subtitle]{let chars=name.encode_utf16().map(u32::from).collect::<Vec<_>>();v.push(chars.len()as u32);v.extend(chars);}
        v.extend([1,0]);
        assert_eq!(identity_values(&v,&small,&large),Some(old));
    }
    #[test]
    fn editor_scenario_ai_dialog(){
        let scripts=vec![(String::new(),"Domyślny".into()),("War.ais".into(),"Wojna".into())];
        let old=AiSettings{computer:true,mode:2,script:"War.ais".into()};
        assert!(!template(&ai_form(2,&old,&scripts)).is_empty());
        assert_eq!(ai_values(&[3,1],&scripts),Some(old));
        assert_eq!(ai_values(&[0,0],&scripts),Some(AiSettings{computer:false,mode:0,script:String::new()}));
        assert!(ai_values(&[5,0],&scripts).is_none());
        assert!(ai_values(&[4,2],&scripts).is_none());
    }
    #[test]
    fn editor_scenario_technology_dialog(){
        let items=vec![("peon".into(),"Chłop".into()),("knight".into(),"Rycerz".into())];
        let current=vec!["peon".into(),"unknown".into()];
        assert!(!template(&technology_form(1,1,&items,&current)).is_empty());
        assert_eq!(technology_values(&current,&items,&[0,1]).unwrap(),vec!["unknown","knight"]);
        assert!(technology_values(&current,&items,&[2,0]).is_none());
    }
    #[test]
    fn editor_scenario_initial_diplomacy_dialog(){
        let f=initial_diplomacy_form(1,2,0x47,8);
        assert!(!template(&f).is_empty());
        assert_eq!(initial_diplomacy_values(1,2,&[2,1,1,1,1,1]),Some(InitialDiplomacy{from:1,to:2,relation:DiplomaticRelation::Ally,sharing:7,mutual:true,shared_victory:true}));
        assert_eq!(initial_diplomacy_values(1,2,&[0,1,1,1,0,0]).unwrap().sharing,0);
        assert!(initial_diplomacy_values(1,1,&[2,1,1,1,1,1]).is_none());
    }
    #[test]
    fn editor_campaign_native_form(){
        let mut d=Draft::default();let (f,ops)=campaign_form(&d,0);
        assert_eq!(ops.len(),5);assert!(!template(&f).is_empty());
        d.import("Pierwsza",retzar::world::editor_catalog::newmap::create(64,"grass").unwrap()).unwrap();
        let (f,ops)=campaign_form(&d,0);
        assert!(ops.contains(&CampaignOp::Link));assert!(ops.contains(&CampaignOp::Export));assert!(!template(&f).is_empty());
    }
    #[test]
    fn editor_trigger_diplomacy_dialog(){
        let players=vec![(2,"Gracz".into()),(4,"Sojusznik".into())];
        assert_eq!(diplomacy_values(&[0,1,2],&players),Some(TriggerAction::Diplomacy{from:2,to:4,relation:DiplomaticRelation::Ally}));
        assert!(diplomacy_values(&[0,0,2],&players).is_none());
        assert!(diplomacy_values(&[0,1,3],&players).is_none());
        assert!(!template(&diplomacy_form(&players)).is_empty());
    }
    #[test]
    fn editor_trigger_quest_dialog(){
        let f=trigger_form(None,&[],false,false,0,false,false,false,true);
        let actions=f.controls.iter().find_map(|c|match &c.kind{Kind::Combo(v,_) if c.id==5101=>Some(v),_=>None}).unwrap();
        assert_eq!(actions, &["Wyświetl komunikat","Dodaj cel misji","Zakończ cel misji","Przejdź do następnej misji (WCM)"]);
        assert!(quest_text_selected(&f,&[0,1]));
        assert!(!quest_text_selected(&f,&[0,2]));
        assert!(!template(&f).is_empty());
    }
    #[test]
    fn editor_trigger_periodic_dialog(){
        let players=vec![(2,"Gracz".into())];
        let f=trigger_form(None,&players,true,false,0,false,false,false,false);
        assert!(wave_form_error(&f,&[2,3,30]).is_none());
        assert!(wave_form_error(&f,&[2,3,9]).is_some());
        assert!(wave_form_error(&f,&[2,0,30]).is_some());
        assert!(wave_form_error(&f,&[1,0,5]).is_none());
    }
    #[test]
    fn editor_trigger_attack_patrol_choices(){
        let players=vec![(2,"Gracz".into())];
        let f=trigger_form(Some(17),&players,true,false,0,true,true,true,false);
        let actions=f.controls.iter().find_map(|c|match &c.kind{Kind::Combo(v,_) if c.id==5101=>Some(v),_=>None}).unwrap();
        assert_eq!(actions[4],"Przesuń zaznaczone jednostki");
        assert_eq!(actions[5],"Patroluj zaznaczonymi jednostkami");
        assert_eq!(actions[6],"Zaatakuj wskazany obiekt");
        assert!(actions[7].contains("G2"));
    }
    #[test]
    fn editor_trigger_owner_dialog(){
        let players=vec![(2,"Sojusznik".into()),(5,"Przeciwnik".into())];
        let f=trigger_form(Some(123),&players,true,false,0,true,true,false,false);
        let actions=f.controls.iter().find_map(|c|match &c.kind{Kind::Combo(v,_) if c.id==5101=>Some(v),_=>None}).unwrap();
        assert_eq!(actions.len(),17);
        assert!(actions[8].contains("G2"));
        assert!(actions[9].contains("G5"));
    }
    #[test]
    fn editor_trigger_move_dialog(){
        let ids=[17,18];
        assert_eq!(move_values(&[1,2,20,30],&ids,64),Some(TriggerAction::Move{ids:ids.to_vec(),rect:[1,2,20,30]}));
        assert!(move_values(&[20,2,1,30],&ids,64).is_none());
        assert!(move_values(&[1,2,64,30],&ids,64).is_none());
        assert!(move_values(&[1,2,20,30],&[],64).is_none());
        let f=move_form(64,Some([4,5,20,21]),2);
        let vals=f.controls.iter().filter_map(|c|match &c.kind{Kind::Bounded(n,_)=>Some(*n),_=>None}).collect::<Vec<_>>();
        assert_eq!(vals,[4,5,20,21]);
        assert!(!template(&f).is_empty());
        let f=trigger_form(None,&[],false,false,3,true,false,false,false);
        assert!(f.controls.iter().any(|c|matches!(&c.kind,Kind::Combo(v,_) if v.iter().any(|s|s=="Przesuń zaznaczone jednostki"))));
    }
    #[test]
    fn editor_trigger_dialog_choices(){
        let f=trigger_form(Some(123),&[(1,"Europa".into()),(4,"Słowianie".into())],false,false,0,false,false,false,false);
        let lists:Vec<_>=f.controls.iter().filter_map(|c|match &c.kind{Kind::Combo(v,_)=>Some(v.len()),_=>None}).collect();
        assert_eq!(lists,[8,9]);assert!(!template(&f).is_empty());
        let area=trigger_form(Some(123),&[],false,true,0,false,false,false,false);
        assert_eq!(area.controls.iter().filter_map(|c|match &c.kind{Kind::Combo(v,_)=>Some(v.len()),_=>None}).collect::<Vec<_>>(),[5,3]);
        assert_eq!(trigger_form(None,&[],false,false,0,false,false,false,false).controls.iter().filter_map(|c|match &c.kind{Kind::Combo(v,_)=>Some(v.len()),_=>None}).collect::<Vec<_>>(),[2,3]);
        assert!(f.controls.iter().all(|c|c.x>=0&&c.y>=0&&c.x+c.w<=f.w&&c.y+c.h<=f.h));
        let group=trigger_form(None,&[],false,false,3,false,false,false,false);
        assert!(group.controls.iter().any(|c|matches!(&c.kind,Kind::Combo(v,_) if v.len()==4&&v[2].starts_with("Dowolna")&&v[3].starts_with("Wszystkie"))));
    }
}
