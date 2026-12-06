//! Native WMP trigger records, restricted to fully understood runtime operations.
//! No changes to the interpreter. Existing scripts are preserved as raw bytes.
use crate::script::{self,Action,Event,Named,Rule,Script,Selector,Area};
use std::collections::BTreeSet;

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum TriggerWhen{Start,Destroyed(u16),GroupDestroyed{ids:Vec<u16>,all:bool},After(u32),Every(u32),KingdomOutcome{player:u8,won:bool},Exists(u16),InArea{id:u16,rect:[u16;4]},GroupInArea{ids:Vec<u16>,all:bool,rect:[u16;4]}}
pub const MAX_DELAY_SECONDS:u32=86_400;
pub const MIN_WAVE_SECONDS:u32=10;
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum TriggerAction{Message(String),Conversation(String),Story{message:String,image:String,sound:String,music:String,seconds:u32,close:bool},Win(u8),Lose(u8),Spawn{class:u16,count:u16,owner:u8,nation:u8,rect:[u16;4]},Move{ids:Vec<u16>,rect:[u16;4]},Owner{ids:Vec<u16>,owner:u8},Patrol{ids:Vec<u16>,rect:[u16;4]},Attack{ids:Vec<u16>,target:u16},AddQuest(String),RemoveQuest(String),Diplomacy{from:u8,to:u8,relation:DiplomaticRelation},LoadMap(String),Status{kingdom:u8,cannot_win:bool,cannot_lose:bool},Destroy{ids:Vec<u16>},Lock{ids:Vec<u16>,unlock:bool}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DiplomaticRelation{Enemy,Neutral,Ally}
impl DiplomaticRelation{
    pub fn attitude(self)->u32{match self{Self::Enemy=>0x10,Self::Neutral=>0x20,Self::Ally=>0x40}}
    /// Runtime requests are high bits; the interpreter combines these with
    /// the current attitude and resolves mutual offers through merge_relation.
    pub fn flags(self)->u32{self.attitude()<<24}
    pub fn from_attitude(flags:u32)->Self{if flags&0x40!=0{Self::Ally}else if flags&0x20!=0{Self::Neutral}else{Self::Enemy}}
    fn from_flags(flags:u32)->Option<Self>{match flags{0x1000_0000=>Some(Self::Enemy),0x2000_0000=>Some(Self::Neutral),0x4000_0000=>Some(Self::Ally),_=>None}}
    pub fn label(self)->&'static str{match self{Self::Enemy=>"Wróg",Self::Neutral=>"Neutralność",Self::Ally=>"Sojusz"}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Trigger{pub when:TriggerWhen,pub action:TriggerAction}
type Res<T>=crate::Result<T>;
pub struct Members{pub header:Vec<u8>,pub events:Vec<u8>,pub actions:Vec<u8>,pub rules:Vec<u8>}
fn strict_lengths(data:&[u8],count:u16)->Res<usize>{
    let mut at=0usize;let mut max=0usize;
    for _ in 0..count{
        let head=data.get(at..at+36).ok_or("Niepełny nagłówek skryptu")?;
        let n=u16::from_le_bytes([head[34],head[35]])as usize;
        at+=36+n;
        if at>data.len(){return Err("Niepełny rekord skryptu".into());}
        max=max.max(n);
    }
    if at!=data.len(){return Err("Nierozpoznana końcówka skryptu; zapis zablokowany".into());}
    Ok(max)
}
fn record(name:&str,kind:u16,body:&[u8])->Res<Vec<u8>>{
    if name.is_empty()||name.len()>31||!name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')||body.len()>u16::MAX as usize{
        return Err("Nieprawidłowy rekord wyzwalacza".into());
    }
    let mut bytes=vec![0;36];bytes[..name.len()].copy_from_slice(name.as_bytes());
    bytes[32..34].copy_from_slice(&kind.to_le_bytes());bytes[34..36].copy_from_slice(&(body.len()as u16).to_le_bytes());
    bytes.extend_from_slice(body);Ok(bytes)
}
fn text(s:&str)->Res<Vec<u8>>{
    if s.contains('\0'){return Err("Tekst zawiera niedozwolony znak".into());}
    let bytes=crate::assets::legacy_bytes(s);
    if crate::assets::legacy_text(&bytes)!=s{return Err("Tekstu nie można zapisać w kodowaniu Tzara".into());}
    let mut out=bytes;out.push(0);Ok(out)
}
/// Validate exactly the message the game will receive, before a dialog closes.
pub fn validate_message(message:&str)->Res<&str>{
    let message=message.trim();
    if message.is_empty()||message.chars().count()>500{return Err("Komunikat musi zawierać 1–500 znaków".into());}
    text(message)?;
    Ok(message)
}
pub const MAX_AREA_UNITS:usize=512;
fn object_area_event(id:u16,rect:[u16;4])->Res<(Vec<u8>,Event)>{
    group_area_event(&[id],true,rect)
}
fn explicit_selector(ids:&[u16],all:bool)->Res<(Vec<u8>,Selector)>{
    if ids.is_empty()||ids.len()>MAX_AREA_UNITS||ids.contains(&0)||ids.iter().copied().collect::<BTreeSet<_>>().len()!=ids.len(){
        return Err("Nieprawidłowa lista obiektów".into());
    }
    let mut body=vec![0,0,0,0,0,0,u8::from(all),0];
    body.extend((ids.len() as u16).to_le_bytes());
    for id in ids{body.extend(id.to_le_bytes());}body.push(0);
    Ok((body,Selector{all,ids:ids.to_vec(),..Default::default()}))
}
fn group_area_event(ids:&[u16],all:bool,rect:[u16;4])->Res<(Vec<u8>,Event)>{
    if rect.iter().any(|&v|v>i16::MAX as u16)||rect[0]>rect[2]||rect[1]>rect[3]{
        return Err("Nieprawidłowy obszar zdarzenia".into());
    }
    let (mut body,selector)=explicit_selector(ids,all)?;
    body.push(0);for v in rect{body.extend((v as u32).to_le_bytes());}body.extend([0,0,0]);
    Ok((body,Event::InArea(selector,Area{rect:rect.map(|v|v as i16),..Default::default()})))
}
pub fn valid_mission_name(name:&str)->bool{
    !name.is_empty()&&name.len()<=80&&name.trim()==name&&name.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b' '|b'_'|b'-'|b'.'))&&name!="."&&name!=".."&&!name.ends_with('.')
}
fn load_map_record(name:&str)->Res<(Vec<u8>,Action)>{
    if !valid_mission_name(name){return Err("Nazwa misji: litery ASCII, cyfry, spacje, kropki, myślniki i podkreślenia".into());}
    let path=format!("MAPS\\{name}.wmp");
    Ok((text(&path)?,Action::LoadMap(path)))
}
fn diplomacy_record(from:u8,to:u8,relation:DiplomaticRelation)->Res<(Vec<u8>,Action)>{
    if !(1..=8).contains(&from)||!(1..=8).contains(&to)||from==to{return Err("Wybierz dwa różne królestwa".into());}
    let flags=relation.flags();
    let mut body=vec![from,to];body.extend(flags.to_le_bytes());
    Ok((body,Action::Diplomacy{from,to,flags}))
}
fn status_record(kingdom:u8,cannot_win:bool,cannot_lose:bool)->Res<(Vec<u8>,Action)>{
    if !(1..=8).contains(&kingdom){return Err("Nieprawidłowe królestwo".into());}
    Ok((vec![kingdom,u8::from(cannot_win),u8::from(cannot_lose)],Action::Status{kingdom,cannot_win,cannot_lose}))
}
fn destroy_record(ids:&[u16])->Res<(Vec<u8>,Action)>{
    let (body,selector)=explicit_selector(ids,false)?;
    Ok((body,Action::Destroy(selector)))
}
fn lock_record(ids:&[u16],unlock:bool)->Res<(Vec<u8>,Action)>{
    let (mut body,selector)=explicit_selector(ids,false)?;
    body.push(u8::from(unlock));Ok((body,Action::Lock(selector,unlock)))
}
fn outcome_event(player:u8,won:bool)->Res<(u16,Vec<u8>,Event)>{
    if !(1..=8).contains(&player){return Err("Nieprawidłowe królestwo".into());}
    let mask=1u16<<(player-1);
    Ok((if won{1006}else{1005},mask.to_le_bytes().to_vec(),if won{Event::Won(mask)}else{Event::Defeated(mask)}))
}
fn owner_record(ids:&[u16],owner:u8)->Res<(Vec<u8>,Action)>{
    if !(1..=8).contains(&owner){return Err("Nieprawidłowe królestwo".into());}
    // Any surviving object is eligible; a missing ID must not block transfer
    // of the other objects (the runtime checks the selector's holds flag).
    let (mut body,selector)=explicit_selector(ids,false)?;
    body.push(owner);
    Ok((body,Action::Owner(selector,owner)))
}
fn move_record(ids:&[u16],rect:[u16;4])->Res<(Vec<u8>,Action)>{
    point_order_record(ids,rect,script::order::MOVE)
}
fn point_order_record(ids:&[u16],rect:[u16;4],order:u8)->Res<(Vec<u8>,Action)>{
    if !matches!(order,script::order::MOVE|script::order::PATROL){return Err("Nieobsługiwany rozkaz punktowy".into());}
    let (mut body,event)=group_area_event(ids,false,rect)?;
    let Event::InArea(selector,area)=event else{unreachable!()};
    body.push(order);
    Ok((body,Action::Order(selector,area,order)))
}
fn attack_record(ids:&[u16],target:u16)->Res<(Vec<u8>,Action)>{
    if target==0||ids.contains(&target){return Err("Nieprawidłowy cel ataku".into());}
    let (mut body,selector)=explicit_selector(ids,false)?;
    body.push(1);body.extend([0;16]);body.extend(target.to_le_bytes());body.push(0);body.push(script::order::ATTACK);
    Ok((body,Action::Order(selector,Area{around:true,object:target,..Default::default()},script::order::ATTACK)))
}
fn spawn_record(class:u16,count:u16,owner:u8,nation:u8,rect:[u16;4])->Res<(Vec<u8>,Action)>{
    if !(1..=1000).contains(&count)||!(1..=8).contains(&owner)||nation==0||rect.iter().any(|&v|v>i16::MAX as u16)||rect[0]>rect[2]||rect[1]>rect[3]{return Err("Nieprawidłowe parametry posiłków".into());}
    let mut body=class.to_le_bytes().to_vec();body.extend(text(&count.to_string())?);body.push(owner);
    body.push(0);for v in rect{body.extend((v as u32).to_le_bytes());}body.extend([0,0,0]);body.push(nation);
    Ok((body,Action::Spawn{class,count:count.to_string(),owner,area:Area{rect:rect.map(|v|v as i16),..Default::default()},civilization:nation}))
}
pub fn append(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],trigger:&Trigger)->Res<Members>{
    if header.len()<20{return Err("Niepełny nagłówek mapy".into());}
    let repeat=matches!(trigger.when,TriggerWhen::Every(_));
    if repeat&&!matches!(&trigger.action,TriggerAction::Spawn{..}){return Err("Cykliczne reguły obsługują tylko posiłki".into());}
    let [nr,na,ne,max]=script::counts(header);
    let mut largest=usize::from(max).max(strict_lengths(events,ne)?).max(strict_lengths(actions,na)?).max(strict_lengths(rules,nr)?);
    let old=Script::parse([nr,na,ne,max],events,actions,rules)?;
    // The historical parser tolerates malformed rule tails. Do not append
    // if references are empty or unresolved, or identifiers are ambiguous.
    let mut used=BTreeSet::new();
    for name in old.events.iter().map(|n|&n.name).chain(old.actions.iter().map(|n|&n.name)).chain(old.rules.iter().map(|n|&n.name)){
        if name.is_empty()||!used.insert(name.to_ascii_lowercase()){return Err("Niejednoznaczne nazwy skryptu".into());}
    }
    if old.rules.iter().any(|r|r.actions.iter().any(|a|old.action(a).is_none())){return Err("Reguła odwołuje się do brakującej akcji".into());}
    let serial=(1..=65535).find(|i|["event","action","rule","delay","keep"].iter().all(|tag|!used.contains(&format!("ot_{tag}_{i}")))).ok_or("Brak wolnych nazw")?;
    let en=format!("ot_event_{serial}");let an=format!("ot_action_{serial}");let rn=format!("ot_rule_{serial}");
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    let delay=if let TriggerWhen::After(seconds)|TriggerWhen::Every(seconds)=trigger.when{
        if !((if repeat{MIN_WAVE_SECONDS}else{1})..=MAX_DELAY_SECONDS).contains(&seconds){return Err("Nieprawidłowy odstęp czasu".into());}
        let name=format!("ot_delay_{serial}");
        let duration=(seconds*1000).to_string();let body=text(&duration)?;
        largest=largest.max(body.len());result.actions.extend(record(&name,27,&body)?);
        Some(Named{name,value:Action::Delay(duration)})
    }else{None};
    let (condition,event_count,expected_event)=match trigger.when{
        TriggerWhen::Start|TriggerWhen::After(_)|TriggerWhen::Every(_)=>("1".to_owned(),ne,None),
        TriggerWhen::KingdomOutcome{player,won}=>{
            let (kind,body,value)=outcome_event(player,won)?;
            largest=largest.max(body.len());result.events.extend(record(&en,kind,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value}))
        }
        TriggerWhen::Exists(id)=>{
            let (body,selector)=explicit_selector(&[id],true)?;
            largest=largest.max(body.len());result.events.extend(record(&en,1000,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value:Event::Exists(selector)}))
        }
        TriggerWhen::GroupDestroyed{ref ids,all}=>{
            if ids.len()<2{return Err("Wymagane co najmniej dwa obiekty".into());}
            let (body,selector)=explicit_selector(ids,all)?;
            largest=largest.max(body.len());result.events.extend(record(&en,1001,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value:Event::Destroyed(selector)}))
        }
        TriggerWhen::Destroyed(id)=>{
            if id==0{return Err("Nie wybrano obiektu".into());}
            // Selector: explicit id list, all=true, one id, count string unused.
            let mut body=vec![0,0,0,0,0,0,1,0,1,0];
            body.extend(id.to_le_bytes());body.push(0);
            largest=largest.max(body.len());result.events.extend(record(&en,1001,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value:Event::Destroyed(Selector{all:true,ids:vec![id],..Default::default()})}))
        }
        TriggerWhen::InArea{id,rect}=>{
            let (body,value)=object_area_event(id,rect)?;
            largest=largest.max(body.len());result.events.extend(record(&en,1004,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value}))
        }
        TriggerWhen::GroupInArea{ref ids,all,rect}=>{
            let (body,value)=group_area_event(ids,all,rect)?;
            largest=largest.max(body.len());result.events.extend(record(&en,1004,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value}))
        }
    };
    let (kind,body,expected_action)=match &trigger.action{
        TriggerAction::Conversation(name)=>{
            if !valid_conversation_name(name){return Err("Nieprawidłowa nazwa rozmowy".into());}
            (20,text(name)?,Action::Conversation(name.clone()))
        }
        TriggerAction::Story{message,image,sound,music,seconds,close}=>{
            let (body,action)=story_body(message,image,sound,music,*seconds,*close)?;(14,body,action)
        }
        TriggerAction::Message(message)=>{
            let message=validate_message(message)?;
            let mut body=text(message)?;body.extend(text("")?);body.extend(text("OpenTzar")?);
            (15,body,Action::Message{text:message.into(),image:String::new(),title:"OpenTzar".into()})
        }
        TriggerAction::AddQuest(message)=>{
            let message=validate_message(message)?;
            if old.actions.iter().any(|a|matches!(&a.value,Action::AddQuest{..})&&script::quest_id(&a.name)==script::quest_id(&an)){
                return Err("Konflikt identyfikatora celu misji".into());
            }
            let mut body=text(message)?;body.extend(text("")?);
            (0,body,Action::AddQuest{text:message.into(),portrait:String::new()})
        }
        TriggerAction::RemoveQuest(name)=>{
            if !quest_choices(header,events,actions,rules)?.iter().any(|(n,_)|n==name){return Err("Brak dostępnego celu misji".into());}
            (1,text(name)?,Action::RemoveQuest(name.clone()))
        }
        TriggerAction::Status{kingdom,cannot_win,cannot_lose}=>{
            let (body,action)=status_record(*kingdom,*cannot_win,*cannot_lose)?;(24,body,action)
        }
        TriggerAction::Destroy{ids}=>{
            let (body,action)=destroy_record(ids)?;(21,body,action)
        }
        TriggerAction::Lock{ids,unlock}=>{
            let (body,action)=lock_record(ids,*unlock)?;(25,body,action)
        }
        TriggerAction::LoadMap(name)=>{
            let (body,action)=load_map_record(name)?;(11,body,action)
        }
        TriggerAction::Diplomacy{from,to,relation}=>{
            let (body,action)=diplomacy_record(*from,*to,*relation)?;(2,body,action)
        }
        TriggerAction::Owner{ids,owner}=>{
            let (body,action)=owner_record(ids,*owner)?;(3,body,action)
        }
        TriggerAction::Patrol{ids,rect}=>{
            let (body,action)=point_order_record(ids,*rect,script::order::PATROL)?;(18,body,action)
        }
        TriggerAction::Attack{ids,target}=>{
            let (body,action)=attack_record(ids,*target)?;(18,body,action)
        }
        TriggerAction::Move{ids,rect}=>{
            let (body,action)=move_record(ids,*rect)?;(18,body,action)
        }
        TriggerAction::Spawn{class,count,owner,nation,rect}=>{
            let (body,action)=spawn_record(*class,*count,*owner,*nation,*rect)?;(16,body,action)
        }
        TriggerAction::Win(player)|TriggerAction::Lose(player)=>{
            if !(1..=8).contains(player){return Err("Nieprawidłowe królestwo".into());}
            let mask=1u16<<(*player-1);let mut body=mask.to_le_bytes().to_vec();body.push(0);
            if matches!(trigger.action,TriggerAction::Win(_)){(9,body,Action::Win(mask,String::new()))}
            else{(8,body,Action::Lose(mask,String::new()))}
        }
    };
    largest=largest.max(body.len());result.actions.extend(record(&an,kind,&body)?);
    let mut names=Vec::new();if let Some(a)=&delay{names.push(a.name.clone());}names.push(an.clone());
    let keep=if repeat{
        let name=format!("ot_keep_{serial}");
        result.actions.extend(record(&name,10,&[])?);names.push(name.clone());
        Some(Named{name,value:Action::KeepRule})
    }else{None};
    let mut body=text(&condition)?;for name in &names{body.extend(text(name)?);}largest=largest.max(body.len());
    // For WMP rules the kind field is the number of action names, not an opcode.
    result.rules.extend(record(&rn,names.len() as u16,&body)?);
    let counts=[nr.checked_add(1).ok_or("Za dużo reguł")?,na.checked_add(names.len()as u16).ok_or("Za dużo akcji")?,event_count,largest as u16];
    for (i,n) in counts.iter().enumerate(){result.header[12+i*2..14+i*2].copy_from_slice(&n.to_le_bytes());}
    // Independently decode with the game parser and compare the entire script,
    // including the event selector, condition and all existing actions/rules.
    let mut expected=old;
    if let Some(event)=expected_event{expected.events.push(event);}
    if let Some(delay)=delay{expected.actions.push(delay);}
    expected.actions.push(Named{name:an,value:expected_action});
    if let Some(keep)=keep{expected.actions.push(keep);}
    expected.rules.push(Rule{name:rn,condition,actions:names});
    let actual=Script::parse(counts,&result.events,&result.actions,&result.rules)?;
    if actual!=expected{return Err("Interpreter nie potwierdził wyzwalacza".into());}
    Ok(result)
}
/// Read only the fully understood, canonical OpenTzar message actions.
fn parsed_members(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Script>{
    if header.len()<20{return Err("Niepełny nagłówek mapy".into());}
    let counts=script::counts(header);
    strict_lengths(events,counts[2])?;strict_lengths(actions,counts[1])?;strict_lengths(rules,counts[0])?;
    let parsed=Script::parse(counts,events,actions,rules)?;
    let mut names=BTreeSet::new();
    for n in parsed.events.iter().map(|n|&n.name).chain(parsed.actions.iter().map(|n|&n.name)).chain(parsed.rules.iter().map(|n|&n.name)){
        if n.is_empty()||!names.insert(n.to_ascii_lowercase()){return Err("Niejednoznaczne nazwy skryptu".into());}
    }
    if parsed.rules.iter().any(|r|r.actions.iter().any(|a|parsed.action(a).is_none())){return Err("Brak akcji reguły".into());}
    Ok(parsed)
}
pub fn valid_conversation_name(name:&str)->bool{
    !name.is_empty()&&name.len()<=31&&name.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')
}
fn story_body(message:&str,image:&str,sound:&str,music:&str,seconds:u32,close:bool)->Res<(Vec<u8>,Action)>{
    let message=validate_message(message)?;
    if seconds>MAX_DELAY_SECONDS||close&&seconds==0{return Err("Automatyczne zamknięcie wymaga dodatniego czasu".into());}
    for path in [image,sound,music]{
        if path.len()>127||path.chars().any(|c|c.is_control())||path.contains("..")||path.contains(':')||path.starts_with('/')||path.starts_with('\\'){return Err("Nieprawidłowa ścieżka zasobu mapy".into());}
    }
    let time=(seconds*1000).to_string();
    let mut body=text(message)?;
    for v in [image,sound,music,time.as_str()]{body.extend(text(v)?);}
    body.push(u8::from(close));
    Ok((body,Action::Story{text:message.into(),image:image.into(),sound:sound.into(),music:music.into(),time,close}))
}
fn message_record(name:&str,message:&str)->Res<Vec<u8>>{
    let mut body=text(validate_message(message)?)?;
    body.extend(text("")?);body.extend(text("OpenTzar")?);
    record(name,15,&body)
}
fn raw_range(data:&[u8],name:&str)->Option<std::ops::Range<usize>>{
    let mut at=0usize;
    while at<data.len(){
        let h=data.get(at..at+36)?;
        let end=at+36+u16::from_le_bytes([h[34],h[35]])as usize;
        let n=h[..32].iter().position(|&b|b==0).unwrap_or(32);
        if &h[..n]==name.as_bytes(){data.get(at..end)?;return Some(at..end);}
        at=end;
    }
    None
}
/// Return exact first-string record boundary without interpreting or
/// reserializing title/image/other bytes from an original scenario.
fn text_record(actions:&[u8],name:&str,kind:u16,old:&str)->Option<(std::ops::Range<usize>,usize)>{
    let range=raw_range(actions,name)?;
    let raw=actions.get(range.clone())?;
    if u16::from_le_bytes([raw[32],raw[33]])!=kind{return None;}
    let n=raw[36..].iter().position(|&b|b==0)?+1;
    if crate::assets::legacy_text(&raw[36..36+n-1])!=old{return None;}
    Some((range,36+n))
}
fn patch_text_record(actions:&[u8],range:std::ops::Range<usize>,end:usize,value:&str)->Res<Vec<u8>>{
    let old=&actions[range];let mut new=old[..36].to_vec();
    new.extend(text(value)?);new.extend_from_slice(&old[end..]);
    let len=u16::try_from(new.len()-36)?;new[34..36].copy_from_slice(&len.to_le_bytes());Ok(new)
}
pub fn editable_messages(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,String)>>{
    let parsed=parsed_members(header,events,actions,rules)?;
    Ok(parsed.actions.iter().filter_map(|a|{
        match &a.value{
            Action::Message{text:message,..} if text_record(actions,&a.name,15,message).is_some()=>Some((a.name.clone(),message.clone())),
            _=>None,
        }
    }).collect())
}
pub fn edit_message(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],name:&str,message:&str)->Res<Members>{
    let message=validate_message(message)?;
    let mut expected=parsed_members(header,events,actions,rules)?;
    let a=expected.actions.iter_mut().find(|a|a.name==name).ok_or("Brak akcji")?;
    let Action::Message{text:old,..}=&mut a.value else{return Err("Wymagany natywny komunikat".into());};
    let (range,end)=text_record(actions,name,15,old).ok_or("Nieobsługiwany rekord komunikatu")?;
    let new_record=patch_text_record(actions,range.clone(),end,message)?;
    *old=message.into();
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    result.actions.splice(range,new_record);
    let mut counts=script::counts(header);
    counts[3]=counts[3].max(strict_lengths(&result.actions,counts[1])? as u16);
    result.header[18..20].copy_from_slice(&counts[3].to_le_bytes());
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Silnik nie potwierdził edycji komunikatu".into());}
    Ok(result)
}
// Deletion is deliberately limited to scripts consisting entirely of the
// canonical records written by this editor. No foreign references are guessed.
pub const MAX_CHAIN_ACTIONS:usize=16;
struct Removal{rule:String,action:String,extras:Vec<String>,delay:Option<String>,keep:Option<String>,event:Option<String>,label:String}
fn canonical_removals(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<Removal>>{
    let parsed=parsed_members(header,events,actions,rules)?;
    let reject=||"Usuwanie dostępne tylko dla prostych wyzwalaczy OpenTzara bez obcych zależności";
    let mut out=Vec::new();let mut used_actions=BTreeSet::new();let mut used_events=BTreeSet::new();
    for r in &parsed.rules{
        let serial=r.name.strip_prefix("ot_rule_").and_then(|n|n.parse::<u16>().ok()).filter(|n|*n>0).ok_or_else(reject)?;
        if r.name!=format!("ot_rule_{serial}"){return Err(reject().into());}
        let an=format!("ot_action_{serial}");let en=format!("ot_event_{serial}");
        let dn=format!("ot_delay_{serial}");let kn=format!("ot_keep_{serial}");
        let repeat=r.condition=="1"&&r.actions.as_slice()==[dn.clone(),an.clone(),kn.clone()];
        let delayed=r.condition=="1"&&r.actions.first()==Some(&dn);
        let main=if repeat{&r.actions[1..2]}else if delayed{&r.actions[1..]}else{&r.actions[..]};
        if main.is_empty()||main.len()>MAX_CHAIN_ACTIONS{return Err(reject().into());}
        // Stable action names survive reordering and removal. Accept only
        // canonical base names and numeric suffixes owned by this rule.
        for name in main{
            if name==&an{continue;}
            let n=name.strip_prefix(&format!("{an}_")).and_then(|n|n.parse::<u16>().ok()).filter(|n|*n>=2).ok_or_else(reject)?;
            if name!=&format!("{an}_{n}"){return Err(reject().into());}
        }
        let an=main[0].clone();
        let extras=main[1..].to_vec();
        let keep=if repeat{
            let a=parsed.actions.iter().find(|x|x.name==kn).ok_or_else(reject)?;
            if a.value!=Action::KeepRule||!used_actions.insert(kn.clone())||record(&kn,10,&[])?.as_slice()!=&actions[raw_range(actions,&kn).ok_or_else(reject)?]{return Err(reject().into());}
            Some(kn)
        }else{None};
        let delay=if !delayed{None}else{
            let a=parsed.actions.iter().find(|x|x.name==dn).ok_or_else(reject)?;
            let Action::Delay(duration)=&a.value else{return Err(reject().into());};
            let ms=duration.parse::<u32>().ok().filter(|n|*n>=(if repeat{MIN_WAVE_SECONDS}else{1})*1000&&*n<=MAX_DELAY_SECONDS*1000&&*n%1000==0).ok_or_else(reject)?;
            if duration!=&ms.to_string()||!used_actions.insert(dn.clone())||record(&dn,27,&text(duration)?)?.as_slice()!=&actions[raw_range(actions,&dn).ok_or_else(reject)?]{return Err(reject().into());}
            Some((dn,ms/1000))
        };
        let mut body=text(&r.condition)?;for name in &r.actions{body.extend(text(name)?);}
        if record(&r.name,r.actions.len() as u16,&body)?.as_slice()!=&rules[raw_range(rules,&r.name).ok_or_else(reject)?]{return Err(reject().into());}
        let event=if r.condition=="1"{None}else{
            if r.condition!=en||!used_events.insert(en.clone()){return Err(reject().into());}
            let ev=parsed.events.iter().find(|x|x.name==en).ok_or_else(reject)?;
            let (kind,body,expected)=match &ev.value{
                Event::Destroyed(selector) if !selector.ids.is_empty()&&(selector.ids.len()>1||selector.all)=>{
                    let (body,selector)=explicit_selector(&selector.ids,selector.all)?;
                    (1001,body,Event::Destroyed(selector))
                }
                Event::Exists(selector) if selector.ids.len()==1&&selector.ids[0]!=0=>{
                    let (body,selector)=explicit_selector(&selector.ids,true)?;
                    (1000,body,Event::Exists(selector))
                }
                Event::InArea(selector,area) if !area.around&&area.object==0&&area.radius.is_empty()&&area.rect.iter().all(|&v|v>=0)=>{
                    let (body,value)=group_area_event(&selector.ids,selector.all,area.rect.map(|v|v as u16))?;
                    (1004,body,value)
                }
                Event::Defeated(mask)|Event::Won(mask) if mask.is_power_of_two()&&*mask<=128=>{
                    outcome_event((mask.trailing_zeros()+1)as u8,matches!(&ev.value,Event::Won(_)))?
                }
                _=>return Err(reject().into()),
            };
            if ev.value!=expected||record(&en,kind,&body)?.as_slice()!=&events[raw_range(events,&en).ok_or_else(reject)?]{return Err(reject().into());}
            Some(en)
        };
        let mut labels=Vec::new();
        for (i,an) in main.iter().enumerate(){
        if !used_actions.insert(an.clone()){return Err(reject().into());}
        let a=parsed.actions.iter().find(|x|&x.name==an).ok_or_else(reject)?;
        if repeat&&!matches!(&a.value,Action::Spawn{..}){return Err(reject().into());}
        if i+1<main.len()&&matches!(&a.value,Action::Win(..)|Action::Lose(..)|Action::LoadMap(_)){return Err("Akcja kończąca musi być ostatnia".into());}
        let (raw,label)=match &a.value{
            Action::Conversation(name) if valid_conversation_name(name)=>(record(&an,20,&text(name)?)?,format!("Rozmowa: {name}")),
            Action::Story{text:msg,image,sound,music,time,close}=>{
                let ms=time.parse::<u32>().map_err(|_|reject())?;
                if ms%1000!=0||time!=&ms.to_string(){return Err(reject().into());}
                let (body,value)=story_body(msg,image,sound,music,ms/1000,*close)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,14,&body)?,format!("Narracja: {}",msg.chars().take(48).collect::<String>()))
            }
            Action::Message{text:msg,image,title} if image.is_empty()&&title=="OpenTzar"=>(message_record(&an,msg)?,format!("Komunikat: {}",msg.chars().take(48).collect::<String>())),
            Action::Win(mask,extra)|Action::Lose(mask,extra) if extra.is_empty()&&mask.is_power_of_two()&&*mask<=128=>{
                let win=matches!(&a.value,Action::Win(..));
                let mut body=mask.to_le_bytes().to_vec();body.push(0);
                (record(&an,if win{9}else{8},&body)?,format!("{} – G{}",if win{"Zwycięstwo"}else{"Porażka"},mask.trailing_zeros()+1))
            }
            Action::AddQuest{text:msg,portrait} if portrait.is_empty()=>{
                let message=validate_message(msg)?;
                let mut body=text(message)?;body.extend(text("")?);
                (record(&an,0,&body)?,format!("Cel: {}",msg.chars().take(48).collect::<String>()))
            }
            Action::RemoveQuest(name)=>{
                let target=parsed.actions.iter().find(|a|a.name==*name&&matches!(&a.value,Action::AddQuest{..})).ok_or_else(reject)?;
                if &target.name==an{return Err(reject().into());}
                (record(&an,1,&text(name)?)?,format!("Zakończ cel {name}"))
            }
            Action::Status{kingdom,cannot_win,cannot_lose}=>{
                let (body,value)=status_record(*kingdom,*cannot_win,*cannot_lose)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,24,&body)?,format!("Status G{kingdom}: nie wygra={}, nie przegra={}",cannot_win,cannot_lose))
            }
            Action::Destroy(selector)=>{
                let (body,value)=destroy_record(&selector.ids)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,21,&body)?,format!("Zniszcz {} obiektów",selector.ids.len()))
            }
            Action::Lock(selector,unlock)=>{
                let (body,value)=lock_record(&selector.ids,*unlock)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,25,&body)?,format!("{} {} jednostek",if *unlock{"Odblokuj"}else{"Zablokuj"},selector.ids.len()))
            }
            Action::LoadMap(path)=>{
                let name=path.strip_prefix("MAPS\\").and_then(|s|s.strip_suffix(".wmp")).ok_or_else(reject)?;
                let (body,value)=load_map_record(name)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,11,&body)?,format!("Następna misja: {name}"))
            }
            Action::Diplomacy{from,to,flags}=>{
                let relation=DiplomaticRelation::from_flags(*flags).ok_or_else(reject)?;
                let (body,value)=diplomacy_record(*from,*to,relation)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,2,&body)?,format!("Dyplomacja G{from} → G{to}: {}",relation.label()))
            }
            Action::Owner(selector,owner)=>{
                let (body,value)=owner_record(&selector.ids,*owner)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,3,&body)?,format!("Przekaż {} obiektów do G{owner}",selector.ids.len()))
            }
            Action::Order(selector,area,kind) if matches!(*kind,script::order::MOVE|script::order::PATROL)&&!area.around&&area.object==0&&area.radius.is_empty()&&area.rect.iter().all(|&v|v>=0)=>{
                let (body,value)=point_order_record(&selector.ids,area.rect.map(|v|v as u16),*kind)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,18,&body)?,format!("{}: {} jednostek",if *kind==script::order::PATROL{"Patrol"}else{"Ruch"},selector.ids.len()))
            }
            Action::Order(selector,area,kind) if *kind==script::order::ATTACK&&area.around=>{
                let (body,value)=attack_record(&selector.ids,area.object)?;
                if a.value!=value{return Err(reject().into());}
                (record(&an,18,&body)?,format!("Atak na #{}: {} jednostek",area.object,selector.ids.len()))
            }
            Action::Spawn{class,count,owner,area,civilization} if !area.around&&area.object==0&&area.radius.is_empty()=>{
                let n=count.parse::<u16>().map_err(|_|reject())?;
                if count!=&n.to_string()||area.rect.iter().any(|&v|v<0){return Err(reject().into());}
                let (body,_)=spawn_record(*class,n,*owner,*civilization,area.rect.map(|v|v as u16))?;
                (record(&an,16,&body)?,format!("Posiłki: {n} × klasa {class}, G{owner}, nacja {civilization}"))
            }
            _=>return Err(reject().into()),
        };
        if raw.as_slice()!=&actions[raw_range(actions,an).ok_or_else(reject)?]{return Err(reject().into());}
        labels.push(label);
        }
        let label=labels.join(" → ");
        let label=if let Some((_,seconds))=&delay{format!("{} {seconds} s: {label}",if repeat{"Co"}else{"Po"})}else{label};
        out.push(Removal{rule:r.name.clone(),action:an,extras,delay:delay.map(|(n,_)|n),keep,event,label});
    }
    if used_actions.len()!=parsed.actions.len()||used_events.len()!=parsed.events.len(){return Err(reject().into());}
    Ok(out)
}
/// Append a native action to a one-shot rule. The existing condition and
/// delay are never duplicated; the original parser checks the complete result.
pub fn chain_choices(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,String)>>{
    let parsed=parsed_members(header,events,actions,rules)?;
    Ok(canonical_removals(header,events,actions,rules)?.into_iter().filter(|r|{
        r.keep.is_none()&&r.extras.len()+1<MAX_CHAIN_ACTIONS&&
        parsed.actions.iter().find(|a|&a.name==r.extras.last().unwrap_or(&r.action)).is_some_and(|a|!matches!(&a.value,Action::Win(..)|Action::Lose(..)|Action::LoadMap(_)))
    }).map(|r|(r.rule,r.label)).collect())
}
pub fn append_to_rule(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],rule:&str,action:&TriggerAction)->Res<Members>{
    if !chain_choices(header,events,actions,rules)?.iter().any(|(name,_)|name==rule){return Err("Reguła cykliczna, zakończona lub nieobsługiwana".into());}
    let mut expected=parsed_members(header,events,actions,rules)?;
    // Reuse the validated single-action encoder. Only its new action
    // record is retained, never the temporary rule.
    let temp=append(header,events,actions,rules,&Trigger{when:TriggerWhen::Start,action:action.clone()})?;
    let parsed=parsed_members(&temp.header,&temp.events,&temp.actions,&temp.rules)?;
    let a=parsed.actions.last().ok_or("Brak nowej akcji")?;
    let r=expected.rules.iter_mut().find(|r|r.name==rule).ok_or("Brak reguły")?;
    if let TriggerAction::RemoveQuest(target)=action{
        if r.actions.iter().any(|name|name==target){return Err("Zakończenie celu musi należeć do innego wyzwalacza".into());}
    }
    let serial=rule.strip_prefix("ot_rule_").ok_or("Nieobsługiwana reguła")?;
    let base=format!("ot_action_{serial}_");
    let last=expected.actions.iter().filter_map(|a|a.name.strip_prefix(&base).and_then(|n|n.parse::<u16>().ok())).max().unwrap_or(1);
    let name=format!("{base}{}",last.checked_add(1).ok_or("Brak wolnych nazw akcji")?);
    if expected.actions.iter().any(|a|a.name.eq_ignore_ascii_case(&name)){return Err("Konflikt nazwy akcji".into());}
    if matches!(&a.value,Action::AddQuest{..})&&expected.actions.iter().any(|a|matches!(&a.value,Action::AddQuest{..})&&script::quest_id(&a.name)==script::quest_id(&name)){return Err("Konflikt identyfikatora celu".into());}
    let raw=&temp.actions[raw_range(&temp.actions,&a.name).ok_or("Brak rekordu")?];
    let kind=u16::from_le_bytes([raw[32],raw[33]]);
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    result.actions.extend(record(&name,kind,&raw[36..])?);
    r.actions.push(name.clone());
    let mut body=text(&r.condition)?;for n in &r.actions{body.extend(text(n)?);}
    result.rules.splice(raw_range(rules,rule).ok_or("Brak rekordu reguły")?,record(rule,r.actions.len()as u16,&body)?);
    expected.actions.push(Named{name,value:a.value.clone()});
    let mut counts=script::counts(header);
    counts[1]=counts[1].checked_add(1).ok_or("Za dużo akcji")?;
    counts[3]=counts[3].max(strict_lengths(&result.actions,counts[1])? as u16).max(strict_lengths(&result.rules,counts[0])? as u16);
    for (i,n) in counts.iter().enumerate(){result.header[12+i*2..14+i*2].copy_from_slice(&n.to_le_bytes());}
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Interpreter nie potwierdził sekwencji".into());}
    canonical_removals(&result.header,&result.events,&result.actions,&result.rules)?;
    Ok(result)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StepEdit{Up,Down,Remove}
/// Native action names are stable; only their order in the rule changes.
pub fn editable_steps(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,Vec<(String,String)>)>>{
    let parsed=parsed_members(header,events,actions,rules)?;
    let choices=canonical_removals(header,events,actions,rules)?;
    let mut out=Vec::new();
    for r in choices.into_iter().filter(|r|r.keep.is_none()&&!r.extras.is_empty()){
        let mut steps=Vec::new();
        for name in std::iter::once(&r.action).chain(&r.extras){
            let a=parsed.actions.iter().find(|a|&a.name==name).ok_or("Brak akcji")?;
            let label=match &a.value{
                Action::Message{text,..}=>format!("Komunikat: {text}"),
                Action::Conversation(name)=>format!("Rozmowa: {name}"),
                Action::Story{text,..}=>format!("Narracja: {text}"),
                Action::AddQuest{text,..}=>format!("Cel: {text}"),
                Action::RemoveQuest(n)=>format!("Zakończ cel {n}"),
                Action::Win(..)=>"Zwycięstwo".into(),
                Action::Lose(..)=>"Porażka".into(),
                Action::LoadMap(n)=>format!("Przejście: {n}"),
                Action::Spawn{class,count,..}=>format!("Posiłki: {count} × {class}"),
                Action::Diplomacy{from,to,..}=>format!("Dyplomacja G{from} → G{to}"),
                Action::Owner(_,owner)=>format!("Zmiana właściciela na G{owner}"),
                Action::Order(_,_,kind)=>format!("Rozkaz {kind}"),
                Action::Status{kingdom,..}=>format!("Status G{kingdom}"),
                Action::Destroy(_)=>"Zniszcz obiekty".into(),
                Action::Lock(_,unlock)=>if *unlock{"Odblokuj jednostki".into()}else{"Zablokuj jednostki".into()},
                _=>return Err("Nieobsługiwana akcja".into()),
            };
            steps.push((name.clone(),label.chars().take(80).collect()));
        }
        out.push((r.rule,steps));
    }
    Ok(out)
}
pub fn edit_step(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],rule:&str,name:&str,edit:StepEdit)->Res<Members>{
    let choice=canonical_removals(header,events,actions,rules)?.into_iter().find(|r|r.rule==rule&&r.keep.is_none()&&!r.extras.is_empty()).ok_or("Wymagana reguła wieloakcyjna")?;
    let mut expected=parsed_members(header,events,actions,rules)?;
    if edit==StepEdit::Remove&&quest_referenced(&expected,name){return Err("Najpierw usuń odwołanie do tego celu misji".into());}
    let r=expected.rules.iter_mut().find(|r|r.name==rule).ok_or("Brak reguły")?;
    let start=usize::from(choice.delay.is_some());
    let index=r.actions.iter().position(|n|n==name).filter(|i|*i>=start).ok_or("Brak właściwej akcji")?;
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    match edit{
        StepEdit::Up if index>start=>r.actions.swap(index,index-1),
        StepEdit::Down if index+1<r.actions.len()=>r.actions.swap(index,index+1),
        StepEdit::Remove=>{
            r.actions.remove(index);
            result.actions.drain(raw_range(actions,name).ok_or("Brak rekordu akcji")?);
            expected.actions.retain(|a|a.name!=name);
        }
        _=>return Err("Akcja znajduje się już na końcu lub początku listy".into()),
    }
    let mut body=text(&r.condition)?;for n in &r.actions{body.extend(text(n)?);}
    result.rules.splice(raw_range(rules,rule).ok_or("Brak rekordu reguły")?,record(rule,r.actions.len()as u16,&body)?);
    let mut counts=script::counts(header);
    counts[1]=expected.actions.len()as u16;
    counts[3]=counts[3].max(strict_lengths(&result.rules,counts[0])? as u16);
    for (i,n) in counts.iter().enumerate(){result.header[12+i*2..14+i*2].copy_from_slice(&n.to_le_bytes());}
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Silnik nie potwierdził edycji akcji".into());}
    canonical_removals(&result.header,&result.events,&result.actions,&result.rules)?;
    Ok(result)
}
/// Reserve every explicit object ID in supported editor-owned rules, even
/// when its original object no longer exists. Unknown scripts fail closed.
pub fn clipboard_reserved_ids(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<BTreeSet<u16>>{
    canonical_removals(header,events,actions,rules)?;
    let parsed=parsed_members(header,events,actions,rules)?;
    Ok(clipboard_ids_from_script(&parsed))
}
/// Used for the hover preview after the native records have been validated.
pub(super) fn clipboard_ids_from_script(parsed:&Script)->BTreeSet<u16>{
    let mut ids=BTreeSet::new();
    for ev in &parsed.events{
        match &ev.value{
            Event::Destroyed(s)|Event::Exists(s)|Event::InArea(s,_)=>ids.extend(s.ids.iter().copied()),
            _=>{}
        }
    }
    for action in &parsed.actions{
        match &action.value{
            Action::Owner(s,_)|Action::Destroy(s)|Action::Lock(s,_)=>ids.extend(s.ids.iter().copied()),
            Action::Order(s,a,_)=>{ids.extend(s.ids.iter().copied());if a.around{ids.insert(a.object);}},
            _=>{}
        }
    }
    ids
}
/// Canonical timers retain their rule names. Imported scripts expose
/// strictly literal Delay records by action name; expressions stay read-only.
fn literal_timer(actions:&[u8],name:&str,value:&str)->Option<u32>{
    let ms=value.parse::<u32>().ok()?;
    if ms%1000!=0||!(1..=MAX_DELAY_SECONDS).contains(&(ms/1000))||value!=ms.to_string(){return None;}
    let (range,end)=text_record(actions,name,27,value)?;
    if end!=range.len(){return None;}Some(ms/1000)
}
pub fn editable_timers(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,u32)>>{
    let parsed=parsed_members(header,events,actions,rules)?;
    let mut out=Vec::new();let mut known=BTreeSet::new();
    if let Ok(choices)=canonical_removals(header,events,actions,rules){
        for choice in choices{
            if let Some(name)=choice.delay{
                let a=parsed.actions.iter().find(|a|a.name==name).ok_or("Brak akcji czasu")?;
                if let Action::Delay(ms)=&a.value{if let Some(seconds)=literal_timer(actions,&name,ms){known.insert(name);out.push((choice.rule,seconds));}}
            }
        }
    }
    for a in &parsed.actions{
        if known.contains(&a.name){continue;}
        if let Action::Delay(ms)=&a.value{
            if let Some(seconds)=literal_timer(actions,&a.name,ms){out.push((a.name.clone(),seconds));}
        }
    }
    Ok(out)
}
pub fn edit_timer(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],rule:&str,seconds:u32)->Res<Members>{
    if !(1..=MAX_DELAY_SECONDS).contains(&seconds){return Err("Czas musi wynosić 1–86400 sekund".into());}
    if !editable_timers(header,events,actions,rules)?.iter().any(|(name,_)|name==rule){return Err("Brak obsługiwanego zegara".into());}
    let choice=canonical_removals(header,events,actions,rules).ok().and_then(|v|v.into_iter().find(|r|r.rule==rule));
    let name=if let Some(choice)=choice{
        if choice.keep.is_some()&&seconds<MIN_WAVE_SECONDS{return Err("Odstęp fal musi wynosić co najmniej 10 sekund".into());}
        choice.delay.ok_or("Wyzwalacz nie jest czasowy")?
    }else{rule.to_owned()};
    let mut expected=parsed_members(header,events,actions,rules)?;
    // A foreign repeating rule may reference this delay: require the same
    // conservative minimum whenever any consuming rule has KeepRule.
    if seconds<MIN_WAVE_SECONDS&&expected.rules.iter().any(|r|r.actions.iter().any(|n|n.eq_ignore_ascii_case(&name))&&
        r.actions.iter().any(|n|expected.actions.iter().any(|a|a.name.eq_ignore_ascii_case(n)&&matches!(&a.value,Action::KeepRule)))){
        return Err("Odstęp cyklu musi wynosić co najmniej 10 sekund".into());
    }
    let a=expected.actions.iter_mut().find(|a|a.name==name).ok_or("Brak akcji czasu")?;
    let Action::Delay(old)=&mut a.value else{return Err("Nieobsługiwany zegar".into());};
    let (range,end)=text_record(actions,&name,27,old).ok_or("Nieobsługiwany rekord czasu")?;
    let duration=(seconds*1000).to_string();
    let new_record=patch_text_record(actions,range.clone(),end,&duration)?;
    *old=duration;
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    result.actions.splice(range,new_record);
    let mut counts=script::counts(header);
    counts[3]=counts[3].max(strict_lengths(&result.actions,counts[1])? as u16);
    result.header[18..20].copy_from_slice(&counts[3].to_le_bytes());
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Silnik nie potwierdził edycji czasu".into());}
    Ok(result)
}
/// Only edit canonical editor-owned Spawn records; never rewrite foreign script dependencies.
pub fn editable_spawns(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,TriggerAction)>>{
    let choices=canonical_removals(header,events,actions,rules)?;
    let parsed=parsed_members(header,events,actions,rules)?;
    let mut out=Vec::new();
    for choice in choices{
        let a=parsed.actions.iter().find(|a|a.name==choice.action).ok_or("Brak akcji")?;
        if !choice.extras.is_empty(){continue;}
        if let Action::Spawn{class,count,owner,area,civilization}=&a.value{
            out.push((choice.rule,TriggerAction::Spawn{class:*class,count:count.parse::<u16>()?,owner:*owner,nation:*civilization,rect:area.rect.map(|v|v as u16)}));
        }
    }
    Ok(out)
}
pub fn edit_spawn(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],rule:&str,action:&TriggerAction)->Res<Members>{
    let TriggerAction::Spawn{class,count,owner,nation,rect}=action else{return Err("Wymagana akcja posiłków".into());};
    let (body,value)=spawn_record(*class,*count,*owner,*nation,*rect)?;
    let choice=canonical_removals(header,events,actions,rules)?.into_iter().find(|r|r.rule==rule).ok_or("Brak wyzwalacza")?;
    let mut expected=parsed_members(header,events,actions,rules)?;
    if !choice.extras.is_empty(){return Err("Edycja posiłków w regule wieloakcyjnej niedostępna".into());}
    let a=expected.actions.iter_mut().find(|a|a.name==choice.action).ok_or("Brak akcji")?;
    if !matches!(&a.value,Action::Spawn{..}){return Err("Wyzwalacz nie tworzy jednostek".into());}
    a.value=value;
    let range=raw_range(actions,&choice.action).ok_or("Brak rekordu akcji")?;
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    result.actions.splice(range,record(&choice.action,16,&body)?);
    let mut counts=script::counts(header);
    counts[3]=counts[3].max(strict_lengths(&result.actions,counts[1])? as u16);
    result.header[18..20].copy_from_slice(&counts[3].to_le_bytes());
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Silnik nie potwierdził edycji posiłków".into());}
    Ok(result)
}
/// Only list editor-owned objectives when all references are understood.
pub fn quest_choices(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,String)>>{
    canonical_removals(header,events,actions,rules)?;
    let parsed=parsed_members(header,events,actions,rules)?;
    Ok(parsed.actions.iter().filter_map(|a|match &a.value{
        Action::AddQuest{text,..}=>Some((a.name.clone(),text.clone())),
        _=>None,
    }).collect())
}
fn quest_referenced(script:&Script,name:&str)->bool{
    script.actions.iter().any(|a|matches!(&a.value,Action::RemoveQuest(target) if target.eq_ignore_ascii_case(name)))
}
pub fn transition_choices(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],player:u8)->Res<Vec<(String,String)>>{
    if !(1..=8).contains(&player){return Err("Brak lokalnego gracza misji".into());}
    let parsed=parsed_members(header,events,actions,rules)?;
    let choices=canonical_removals(header,events,actions,rules)?;
    Ok(choices.into_iter().filter(|r|r.extras.is_empty()&&parsed.actions.iter().any(|a|a.name==r.action&&matches!(&a.value,Action::Win(mask,extra) if *mask==1u16<<(player-1)&&extra.is_empty()))).map(|r|(r.rule,r.label)).collect())
}
pub fn replace_win_with_transition(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],rule:&str,player:u8,target:&str)->Res<Members>{
    if !transition_choices(header,events,actions,rules,player)?.iter().any(|(n,_)|n==rule){return Err("Wymagany własny wyzwalacz zwycięstwa lokalnego gracza".into());}
    let choice=canonical_removals(header,events,actions,rules)?.into_iter().find(|r|r.rule==rule).ok_or("Brak reguły")?;
    let (body,value)=load_map_record(target)?;
    let mut expected=parsed_members(header,events,actions,rules)?;
    expected.actions.iter_mut().find(|a|a.name==choice.action).ok_or("Brak akcji")?.value=value;
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    result.actions.splice(raw_range(actions,&choice.action).ok_or("Brak rekordu")?,record(&choice.action,11,&body)?);
    let mut counts=script::counts(header);
    counts[3]=counts[3].max(strict_lengths(&result.actions,counts[1])? as u16);
    result.header[18..20].copy_from_slice(&counts[3].to_le_bytes());
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Kontrola przejścia nieudana".into());}
    Ok(result)
}
pub fn removable_triggers(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8])->Res<Vec<(String,String)>>{
    let parsed=parsed_members(header,events,actions,rules)?;
    Ok(canonical_removals(header,events,actions,rules)?.into_iter().filter(|r|!std::iter::once(&r.action).chain(&r.extras).any(|name|quest_referenced(&parsed,name))).map(|r|(r.rule,r.label)).collect())
}
pub fn remove_trigger(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],name:&str)->Res<Members>{
    let choice=canonical_removals(header,events,actions,rules)?.into_iter().find(|r|r.rule==name).ok_or("Brak wyzwalacza")?;
    let script=parsed_members(header,events,actions,rules)?;
    if std::iter::once(&choice.action).chain(&choice.extras).any(|name|quest_referenced(&script,name)){return Err("Najpierw usuń wyzwalacze zakończenia tego celu".into());}
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    result.rules.drain(raw_range(rules,&choice.rule).ok_or("Brak reguły")?);
    result.actions.drain(raw_range(actions,&choice.action).ok_or("Brak akcji")?);
    let mut expected=parsed_members(header,events,actions,rules)?;
    expected.rules.retain(|r|r.name!=choice.rule);
    expected.actions.retain(|a|a.name!=choice.action);
    for extra in &choice.extras{
        let range=raw_range(&result.actions,extra).ok_or("Brak dodatkowej akcji")?;
        result.actions.drain(range);expected.actions.retain(|a|&a.name!=extra);
    }
    if let Some(keep)=&choice.keep{
        let range=raw_range(&result.actions,keep).ok_or("Brak akcji powtarzania")?;
        result.actions.drain(range);expected.actions.retain(|a|&a.name!=keep);
    }
    if let Some(delay)=&choice.delay{
        let range=raw_range(&result.actions,delay).ok_or("Brak akcji czasu")?;
        result.actions.drain(range);expected.actions.retain(|a|&a.name!=delay);
    }
    if let Some(event)=&choice.event{
        result.events.drain(raw_range(events,event).ok_or("Brak zdarzenia")?);
        expected.events.retain(|e|&e.name!=event);
    }
    let counts=[expected.rules.len()as u16,expected.actions.len()as u16,expected.events.len()as u16,script::counts(header)[3]];
    for (i,n) in counts.iter().enumerate(){result.header[12+i*2..14+i*2].copy_from_slice(&n.to_le_bytes());}
    if Script::parse(counts,&result.events,&result.actions,&result.rules)?!=expected{return Err("Silnik nie potwierdził usunięcia wyzwalacza".into());}
    Ok(result)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_trigger_owner_roundtrip(){
        let h=vec![0;1570];
        let trigger=Trigger{when:TriggerWhen::After(5),action:TriggerAction::Owner{ids:vec![17,18,42],owner:2}};
        let a=append(&h,&[],&[],&[],&trigger).unwrap();
        let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(parsed.actions[1].value,Action::Owner(Selector{all:false,ids:vec![17,18,42],..Default::default()},2));
        let b=edit_timer(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",10).unwrap();
        assert_eq!(editable_timers(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_rule_1".into(),10)]);
        let c=remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1").unwrap();
        assert!(c.actions.is_empty()&&c.rules.is_empty());
        for (ids,owner) in [(vec![],1),(vec![0],1),(vec![17,17],1),(vec![17],0),(vec![17],9)]{
            assert!(owner_record(&ids,owner).is_err());
        }
    }
    #[test]
    fn editor_trigger_campaign_status_and_events(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Status{kingdom:1,cannot_win:true,cannot_lose:false}}).unwrap();
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::KingdomOutcome{player:2,won:false},action:TriggerAction::LoadMap("Druga".into())}).unwrap();
        let c=append(&b.header,&b.events,&b.actions,&b.rules,&Trigger{when:TriggerWhen::Exists(17),action:TriggerAction::Lock{ids:vec![17,18],unlock:false}}).unwrap();
        let d=append(&c.header,&c.events,&c.actions,&c.rules,&Trigger{when:TriggerWhen::After(15),action:TriggerAction::Destroy{ids:vec![42]}}).unwrap();
        let p=Script::parse(script::counts(&d.header),&d.events,&d.actions,&d.rules).unwrap();
        assert_eq!(p.events[0].value,Event::Defeated(2));
        assert_eq!(p.events[1].value,Event::Exists(Selector{all:true,ids:vec![17],..Default::default()}));
        assert!(matches!(&p.actions[0].value,Action::Status{kingdom:1,cannot_win:true,cannot_lose:false}));
        assert_eq!(p.actions[2].value,Action::Lock(Selector{all:false,ids:vec![17,18],..Default::default()},false));
        assert_eq!(p.actions[4].value,Action::Destroy(Selector{all:false,ids:vec![42],..Default::default()}));
        assert_eq!(removable_triggers(&d.header,&d.events,&d.actions,&d.rules).unwrap().len(),4);
        assert!(outcome_event(0,false).is_err());
    }
    #[test]
    fn editor_trigger_event_story_and_dialogue(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(5),action:TriggerAction::Conversation("ot_talk_1".into())}).unwrap();
        let story=TriggerAction::Story{message:"Bitwa".into(),image:"user.bmp".into(),sound:"voice.wav".into(),music:"theme.mid".into(),seconds:10,close:true};
        let b=append_to_rule(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",&story).unwrap();
        let p=parsed_members(&b.header,&b.events,&b.actions,&b.rules).unwrap();
        assert_eq!(p.actions[1].value,Action::Conversation("ot_talk_1".into()));
        assert_eq!(p.actions[2].value,Action::Story{text:"Bitwa".into(),image:"user.bmp".into(),sound:"voice.wav".into(),music:"theme.mid".into(),time:"10000".into(),close:true});
        assert_eq!(editable_steps(&b.header,&b.events,&b.actions,&b.rules).unwrap()[0].1.len(),2);
        let c=remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1").unwrap();
        assert!(parsed_members(&c.header,&c.events,&c.actions,&c.rules).unwrap().actions.is_empty());
    }
    #[test]
    fn editor_trigger_pack_stable_order_and_remove(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(15),action:TriggerAction::Message("Alarm".into())}).unwrap();
        let b=append_to_rule(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",&TriggerAction::AddQuest("Obrona".into())).unwrap();
        let c=append_to_rule(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1",&TriggerAction::Win(1)).unwrap();
        let d=edit_step(&c.header,&c.events,&c.actions,&c.rules,"ot_rule_1","ot_action_1_2",StepEdit::Up).unwrap();
        assert_eq!(d.actions,c.actions);
        let parsed=parsed_members(&d.header,&d.events,&d.actions,&d.rules).unwrap();
        assert_eq!(parsed.rules[0].actions,["ot_delay_1","ot_action_1_2","ot_action_1","ot_action_1_3"]);
        assert!(edit_step(&d.header,&d.events,&d.actions,&d.rules,"ot_rule_1","ot_action_1_3",StepEdit::Up).is_err());
        let e=edit_step(&d.header,&d.events,&d.actions,&d.rules,"ot_rule_1","ot_action_1",StepEdit::Remove).unwrap();
        let e=edit_step(&e.header,&e.events,&e.actions,&e.rules,"ot_rule_1","ot_action_1_3",StepEdit::Remove).unwrap();
        let f=append_to_rule(&e.header,&e.events,&e.actions,&e.rules,"ot_rule_1",&TriggerAction::Message("Dalej".into())).unwrap();
        let p=parsed_members(&f.header,&f.events,&f.actions,&f.rules).unwrap();
        assert_eq!(p.rules[0].actions,["ot_delay_1","ot_action_1_2","ot_action_1_3"]);
        assert_eq!(editable_steps(&f.header,&f.events,&f.actions,&f.rules).unwrap()[0].1.len(),2);
        let q=append(&f.header,&f.events,&f.actions,&f.rules,&Trigger{when:TriggerWhen::After(30),action:TriggerAction::RemoveQuest("ot_action_1_2".into())}).unwrap();
        assert!(edit_step(&q.header,&q.events,&q.actions,&q.rules,"ot_rule_1","ot_action_1_2",StepEdit::Remove).is_err());
    }
    #[test]
    fn editor_trigger_pack_group_destroyed(){
        let h=vec![0;1570];
        for all in [true,false]{
            let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::GroupDestroyed{ids:vec![4,7,9],all},action:TriggerAction::Message("Alarm".into())}).unwrap();
            let p=parsed_members(&a.header,&a.events,&a.actions,&a.rules).unwrap();
            assert_eq!(p.events[0].value,Event::Destroyed(Selector{all,ids:vec![4,7,9],..Default::default()}));
            assert_eq!(clipboard_reserved_ids(&a.header,&a.events,&a.actions,&a.rules).unwrap(),BTreeSet::from([4,7,9]));
            assert_eq!(removable_triggers(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),1);
        }
    }
    #[test]
    fn editor_trigger_chain_roundtrip(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(15),action:TriggerAction::Message("Alarm".into())}).unwrap();
        let b=append_to_rule(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",&TriggerAction::Owner{ids:vec![4,7],owner:2}).unwrap();
        let c=append_to_rule(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1",&TriggerAction::Attack{ids:vec![4,7],target:9}).unwrap();
        let d=append_to_rule(&c.header,&c.events,&c.actions,&c.rules,"ot_rule_1",&TriggerAction::Win(1)).unwrap();
        let p=Script::parse(script::counts(&d.header),&d.events,&d.actions,&d.rules).unwrap();
        assert_eq!(p.rules.len(),1);assert_eq!(p.rules[0].condition,"1");
        assert_eq!(p.rules[0].actions,["ot_delay_1","ot_action_1","ot_action_1_2","ot_action_1_3","ot_action_1_4"]);
        assert_eq!(p.actions[0].value,Action::Delay("15000".into()));
        assert_eq!(p.actions[4].value,Action::Win(1,String::new()));
        assert_eq!(clipboard_reserved_ids(&d.header,&d.events,&d.actions,&d.rules).unwrap(),BTreeSet::from([4,7,9]));
        assert!(append_to_rule(&d.header,&d.events,&d.actions,&d.rules,"ot_rule_1",&TriggerAction::Message("Za późno".into())).is_err());
        let e=edit_timer(&d.header,&d.events,&d.actions,&d.rules,"ot_rule_1",30).unwrap();
        assert_eq!(editable_timers(&e.header,&e.events,&e.actions,&e.rules).unwrap(),vec![("ot_rule_1".into(),30)]);
        let n=append(&e.header,&e.events,&e.actions,&e.rules,&Trigger{when:TriggerWhen::Destroyed(11),action:TriggerAction::Message("Inna reguła".into())}).unwrap();
        let removed=remove_trigger(&n.header,&n.events,&n.actions,&n.rules,"ot_rule_1").unwrap();
        let p=Script::parse(script::counts(&removed.header),&removed.events,&removed.actions,&removed.rules).unwrap();
        assert_eq!(p.rules.len(),1);assert_eq!(p.actions.len(),1);assert_eq!(p.events.len(),1);
        assert_eq!(p.rules[0].name,"ot_rule_2");
    }
    #[test]
    fn editor_trigger_chain_repeat_and_limit(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Every(10),action:TriggerAction::Spawn{class:1,count:3,owner:1,nation:1,rect:[2,3,4,5]}}).unwrap();
        assert!(chain_choices(&a.header,&a.events,&a.actions,&a.rules).unwrap().is_empty());
        let mut a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Pierwsza".into())}).unwrap();
        for _ in 1..MAX_CHAIN_ACTIONS{
            a=append_to_rule(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",&TriggerAction::Message("Następna".into())).unwrap();
        }
        assert!(chain_choices(&a.header,&a.events,&a.actions,&a.rules).unwrap().is_empty());
        assert!(append_to_rule(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",&TriggerAction::Win(1)).is_err());
    }
    #[test]
    fn editor_trigger_campaign_link_existing_win(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(15),action:TriggerAction::Win(1)}).unwrap();
        assert_eq!(transition_choices(&a.header,&a.events,&a.actions,&a.rules,1).unwrap().len(),1);
        assert!(transition_choices(&a.header,&a.events,&a.actions,&a.rules,2).unwrap().is_empty());
        let b=replace_win_with_transition(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",1,"02 Obrona").unwrap();
        assert_eq!(b.events,a.events);assert_eq!(b.rules,a.rules);
        let parsed=Script::parse(script::counts(&b.header),&b.events,&b.actions,&b.rules).unwrap();
        assert_eq!(parsed.actions[0].value,Action::Delay("15000".into()));
        assert_eq!(parsed.actions[1].value,Action::LoadMap("MAPS\\02 Obrona.wmp".into()));
    }
    #[test]
    fn editor_trigger_campaign_transition(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(10),action:TriggerAction::LoadMap("02 Obrona".into())}).unwrap();
        let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(parsed.actions[1].value,Action::LoadMap("MAPS\\02 Obrona.wmp".into()));
        assert_eq!(removable_triggers(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),1);
        for name in ["","../bad","a/b","a\\b","bad=1","bad\nname",".."," bad"]{assert!(load_map_record(name).is_err());}
    }
    #[test]
    fn editor_trigger_diplomacy_roundtrip(){
        let h=vec![0;1570];
        let mut a=Members{header:h,events:vec![],actions:vec![],rules:vec![]};
        for relation in [DiplomaticRelation::Enemy,DiplomaticRelation::Neutral,DiplomaticRelation::Ally]{
            let trigger=Trigger{when:TriggerWhen::After(15),action:TriggerAction::Diplomacy{from:2,to:1,relation}};
            a=append(&a.header,&a.events,&a.actions,&a.rules,&trigger).unwrap();
            let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
            assert_eq!(parsed.actions.last().unwrap().value,Action::Diplomacy{from:2,to:1,flags:relation.flags()});
        }
        assert_eq!(editable_timers(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),3);
        let b=remove_trigger(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_2").unwrap();
        assert_eq!(removable_triggers(&b.header,&b.events,&b.actions,&b.rules).unwrap().len(),2);
        for (from,to) in [(0,1),(1,1),(1,9)]{assert!(diplomacy_record(from,to,DiplomaticRelation::Ally).is_err());}
        assert_eq!(DiplomaticRelation::Ally.flags(),0x4000_0000);
        assert_eq!(DiplomaticRelation::Neutral.flags(),0x2000_0000);
        assert_eq!(DiplomaticRelation::Enemy.flags(),0x1000_0000);
        assert!(DiplomaticRelation::from_flags(0x30).is_none());
    }
    #[test]
    fn editor_trigger_quest_roundtrip(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::AddQuest("Obroń miasto".into())}).unwrap();
        assert_eq!(quest_choices(&a.header,&a.events,&a.actions,&a.rules).unwrap(),vec![("ot_action_1".into(),"Obroń miasto".into())]);
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::After(60),action:TriggerAction::RemoveQuest("ot_action_1".into())}).unwrap();
        let parsed=Script::parse(script::counts(&b.header),&b.events,&b.actions,&b.rules).unwrap();
        assert_eq!(parsed.actions[0].value,Action::AddQuest{text:"Obroń miasto".into(),portrait:String::new()});
        assert_eq!(parsed.actions[2].value,Action::RemoveQuest("ot_action_1".into()));
        assert!(remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1").is_err());
        assert_eq!(removable_triggers(&b.header,&b.events,&b.actions,&b.rules).unwrap().len(),1);
        let c=remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_2").unwrap();
        assert_eq!(c.actions,a.actions);
        assert!(remove_trigger(&c.header,&c.events,&c.actions,&c.rules,"ot_rule_1").is_ok());
        assert!(append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::RemoveQuest("missing".into())}).is_err());
        assert!(append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::AddQuest(" ".into())}).is_err());
    }
    #[test]
    fn editor_trigger_periodic_spawn(){
        let h=vec![0;1570];
        let action=TriggerAction::Spawn{class:crate::world::class::PEON as u16,count:5,owner:1,nation:1,rect:[2,3,8,9]};
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Every(30),action:action.clone()}).unwrap();
        let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(parsed.rules[0].actions,["ot_delay_1","ot_action_1","ot_keep_1"]);
        assert_eq!(parsed.actions[0].value,Action::Delay("30000".into()));
        assert!(matches!(&parsed.actions[1].value,Action::Spawn{..}));
        assert_eq!(parsed.actions[2].value,Action::KeepRule);
        assert!(edit_timer(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",9).is_err());
        let b=edit_timer(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1",60).unwrap();
        assert_eq!(editable_timers(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_rule_1".into(),60)]);
        assert_eq!(editable_spawns(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_rule_1".into(),action.clone())]);
        let c=remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1").unwrap();
        assert!(c.actions.is_empty()&&c.rules.is_empty()&&c.events.is_empty());
        assert!(append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Every(9),action}).is_err());
        assert!(append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Every(30),action:TriggerAction::Win(1)}).is_err());
    }
    #[test]
    fn editor_trigger_patrol_attack_roundtrip(){
        let h=vec![0;1570];
        let ids=vec![17,18];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(5),action:TriggerAction::Patrol{ids:ids.clone(),rect:[5,6,9,10]}}).unwrap();
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::Start,action:TriggerAction::Attack{ids:ids.clone(),target:42}}).unwrap();
        let parsed=Script::parse(script::counts(&b.header),&b.events,&b.actions,&b.rules).unwrap();
        let selector=Selector{all:false,ids,..Default::default()};
        assert_eq!(parsed.actions[1].value,Action::Order(selector.clone(),Area{rect:[5,6,9,10],..Default::default()},script::order::PATROL));
        assert_eq!(parsed.actions[2].value,Action::Order(selector,Area{around:true,object:42,..Default::default()},script::order::ATTACK));
        assert_eq!(removable_triggers(&b.header,&b.events,&b.actions,&b.rules).unwrap().len(),2);
        let c=remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_2").unwrap();
        assert_eq!(c.actions,a.actions);
        assert!(attack_record(&[17],17).is_err());
        assert!(attack_record(&[17],0).is_err());
        assert!(attack_record(&[],42).is_err());
    }
    #[test]
    fn editor_trigger_move_roundtrip(){
        let h=vec![0;1570];
        let trigger=Trigger{when:TriggerWhen::After(7),action:TriggerAction::Move{ids:vec![17,18,42],rect:[5,6,9,10]}};
        let a=append(&h,&[],&[],&[],&trigger).unwrap();
        let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(parsed.actions[1].value,Action::Order(Selector{all:false,ids:vec![17,18,42],..Default::default()},Area{rect:[5,6,9,10],..Default::default()},script::order::MOVE));
        assert_eq!(editable_timers(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),1);
        let b=remove_trigger(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1").unwrap();
        assert!(b.actions.is_empty()&&b.rules.is_empty());
        assert!(move_record(&[],[0,0,1,1]).is_err());
        assert!(move_record(&[17,17],[0,0,1,1]).is_err());
        assert!(move_record(&[17],[2,1,1,2]).is_err());
    }
    #[test]
    fn editor_trigger_group_in_area_roundtrip(){
        let h=vec![0;1570];
        let mut a=Members{header:h,events:vec![],actions:vec![],rules:vec![]};
        for all in [false,true]{
            let trigger=Trigger{when:TriggerWhen::GroupInArea{ids:vec![17,18,42],all,rect:[3,4,8,9]},action:TriggerAction::Message("Cel".into())};
            a=append(&a.header,&a.events,&a.actions,&a.rules,&trigger).unwrap();
            let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
            assert_eq!(parsed.events.last().unwrap().value,Event::InArea(Selector{all,ids:vec![17,18,42],..Default::default()},Area{rect:[3,4,8,9],..Default::default()}));
        }
        let b=remove_trigger(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1").unwrap();
        let parsed=Script::parse(script::counts(&b.header),&b.events,&b.actions,&b.rules).unwrap();
        assert_eq!(parsed.events.len(),1);
        assert!(matches!(&parsed.events[0].value,Event::InArea(s,_) if s.all&&s.ids==[17,18,42]));
        for ids in [vec![],vec![0,1],vec![17,17],vec![1;MAX_AREA_UNITS+1]]{
            assert!(group_area_event(&ids,false,[3,4,8,9]).is_err());
        }
    }
    #[test]
    fn editor_trigger_in_area_roundtrip(){
        let h=vec![0;1570];
        let trigger=Trigger{when:TriggerWhen::InArea{id:17,rect:[3,4,8,9]},action:TriggerAction::Message("Cel".into())};
        let a=append(&h,&[],&[],&[],&trigger).unwrap();
        let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(parsed.events[0].value,Event::InArea(Selector{all:true,ids:vec![17],..Default::default()},Area{rect:[3,4,8,9],..Default::default()}));
        assert_eq!(parsed.rules[0].condition,"ot_event_1");
        assert_eq!(removable_triggers(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),1);
        let b=remove_trigger(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1").unwrap();
        assert!(b.events.is_empty()&&b.actions.is_empty()&&b.rules.is_empty());
        assert!(object_area_event(0,[3,4,8,9]).is_err());
        assert!(object_area_event(17,[8,4,3,9]).is_err());
        assert!(object_area_event(17,[3,4,65535,9]).is_err());
    }
    #[test]
    fn editor_trigger_edit_spawn(){
        let h=vec![0;1570];let class=crate::world::class::PEON as u16;
        let old=TriggerAction::Spawn{class,count:5,owner:1,nation:1,rect:[2,3,8,9]};
        let new=TriggerAction::Spawn{class,count:42,owner:2,nation:4,rect:[10,11,30,31]};
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(5),action:old.clone()}).unwrap();
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::Start,action:TriggerAction::Win(1)}).unwrap();
        assert_eq!(editable_spawns(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_rule_1".into(),old)]);
        let c=edit_spawn(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1",&new).unwrap();
        assert_eq!(c.events,b.events);assert_eq!(c.rules,b.rules);
        assert!(c.actions.ends_with(&b.actions[a.actions.len()..]));
        assert_eq!(editable_spawns(&c.header,&c.events,&c.actions,&c.rules).unwrap(),vec![("ot_rule_1".into(),new.clone())]);
        assert_eq!(editable_timers(&c.header,&c.events,&c.actions,&c.rules).unwrap(),vec![("ot_rule_1".into(),5)]);
        assert!(edit_spawn(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_2",&new).is_err());
        let mut foreign=b.rules.clone();foreign[0]=b'x';
        assert!(edit_spawn(&b.header,&b.events,&b.actions,&foreign,"ot_rule_1",&new).is_err());
    }
    #[test]
    fn editor_trigger_spawn_roundtrip(){
        let h=vec![0;1570];
        let class=crate::world::class::PEON as u16;
        let action=TriggerAction::Spawn{class,count:12,owner:1,nation:4,rect:[10,11,20,21]};
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(5),action:action.clone()}).unwrap();
        let parsed=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(parsed.actions[1].value,Action::Spawn{class,count:"12".into(),owner:1,area:Area{rect:[10,11,20,21],..Default::default()},civilization:4});
        assert_eq!(editable_timers(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),1);
        let b=remove_trigger(&a.header,&a.events,&a.actions,&a.rules,"ot_rule_1").unwrap();
        assert!(b.actions.is_empty()&&b.rules.is_empty());
        for (count,rect) in [(0,[1,1,2,2]),(1001,[1,1,2,2]),(1,[2,1,1,2]),(1,[1,1,65535,2])]{
            assert!(spawn_record(class,count,1,4,rect).is_err());
        }
    }
    #[test]
    fn editor_trigger_message_validation(){
        assert_eq!(validate_message("  Witaj!  ").unwrap(),"Witaj!");
        assert!(validate_message("   ").is_err());
        assert!(validate_message("a\0b").is_err());
        // The engine can preserve UTF-8 in legacy text. Test the actual
        // codec contract rather than assuming every non-CP1250 character fails.
        for sample in ["Zażółć gęślą jaźń","🙂","漢字"]{
            let bytes=crate::assets::legacy_bytes(sample);
            let lossless=crate::assets::legacy_text(&bytes)==sample;
            assert_eq!(validate_message(sample).is_ok(),lossless);
            if lossless{
                let h=vec![0;1570];
                let trigger=Trigger{when:TriggerWhen::Start,action:TriggerAction::Message(sample.into())};
                let m=append(&h,&[],&[],&[],&trigger).unwrap();
                let parsed=Script::parse(script::counts(&m.header),&m.events,&m.actions,&m.rules).unwrap();
                assert!(matches!(&parsed.actions[0].value,Action::Message{text,..} if text==sample));
            }
        }
        assert!(validate_message(&"x".repeat(501)).is_err());
        assert!(validate_message(&"x".repeat(500)).is_ok());
    }
    #[test]
    fn editor_trigger_edit_timer(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(1),action:TriggerAction::Win(1)}).unwrap();
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())}).unwrap();
        assert_eq!(editable_timers(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_rule_1".into(),1)]);
        let c=edit_timer(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1",MAX_DELAY_SECONDS).unwrap();
        assert_eq!(c.events,b.events);assert_eq!(c.rules,b.rules);
        assert!(c.actions.ends_with(&b.actions[raw_range(&b.actions,"ot_action_1").unwrap().start..]));
        assert_eq!(editable_timers(&c.header,&c.events,&c.actions,&c.rules).unwrap()[0].1,MAX_DELAY_SECONDS);
        assert_eq!(&c.header[..18],&b.header[..18]);assert_eq!(&c.header[20..],&b.header[20..]);
        for seconds in [0,MAX_DELAY_SECONDS+1,u32::MAX]{assert!(edit_timer(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1",seconds).is_err());}
        assert!(edit_timer(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_2",5).is_err());
        let mut foreign=b.rules.clone();foreign[0]=b'x';
        assert!(edit_timer(&b.header,&b.events,&b.actions,&foreign,"ot_rule_1",5).is_err());
    }
    #[test]
    fn editor_trigger_timed_roundtrip(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(30),action:TriggerAction::Message("Czas".into())}).unwrap();
        assert_eq!(script::counts(&a.header)[..3],[1,2,0]);
        assert_eq!(u16::from_le_bytes([a.rules[32],a.rules[33]]),2);
        let p=Script::parse(script::counts(&a.header),&a.events,&a.actions,&a.rules).unwrap();
        assert_eq!(p.actions[0].value,Action::Delay("30000".into()));
        assert_eq!(p.rules[0].actions,vec!["ot_delay_1".to_owned(),"ot_action_1".to_owned()]);
        assert_eq!(editable_messages(&a.header,&a.events,&a.actions,&a.rules).unwrap().len(),1);
        let b=edit_message(&a.header,&a.events,&a.actions,&a.rules,"ot_action_1","Nowy").unwrap();
        let c=append(&b.header,&b.events,&b.actions,&b.rules,&Trigger{when:TriggerWhen::Start,action:TriggerAction::Win(1)}).unwrap();
        let d=remove_trigger(&c.header,&c.events,&c.actions,&c.rules,"ot_rule_1").unwrap();
        assert_eq!(&d.actions[..],&c.actions[b.actions.len()..]);assert_eq!(script::counts(&d.header)[..3],[1,1,0]);
        for seconds in [0,MAX_DELAY_SECONDS+1,u32::MAX]{assert!(append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(seconds),action:TriggerAction::Win(1)}).is_err());}
    }
    #[test]
    fn editor_trigger_remove_preserves_other_records(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())}).unwrap();
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::Destroyed(123),action:TriggerAction::Win(4)}).unwrap();
        assert_eq!(removable_triggers(&b.header,&b.events,&b.actions,&b.rules).unwrap().len(),2);
        let c=remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"ot_rule_1").unwrap();
        assert_eq!(c.events,b.events);assert_eq!(&c.actions[..],&b.actions[a.actions.len()..]);assert_eq!(&c.rules[..],&b.rules[a.rules.len()..]);
        assert_eq!(script::counts(&c.header)[..3],[1,1,1]);
        let d=remove_trigger(&c.header,&c.events,&c.actions,&c.rules,"ot_rule_2").unwrap();
        assert!(d.actions.is_empty()&&d.events.is_empty()&&d.rules.is_empty());
        assert_eq!(script::counts(&d.header)[..3],[0,0,0]);
        assert!(remove_trigger(&b.header,&b.events,&b.actions,&b.rules,"missing").is_err());
        let mut foreign=b.rules.clone();foreign[0]=b'x';
        assert!(remove_trigger(&b.header,&b.events,&b.actions,&foreign,"ot_rule_2").is_err());
    }
    #[test]
    fn editor_trigger_imported_message_and_literal_delay(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::After(15),action:TriggerAction::Message("Witaj".into())}).unwrap();
        let mut actions=a.actions.clone();
        let range=raw_range(&actions,"ot_action_1").unwrap();
        let mut body=text("Stary tekst").unwrap();body.extend(text("portrait.bmp").unwrap());body.extend(text("Kapitan").unwrap());
        actions.splice(range,record("ot_action_1",15,&body).unwrap());
        let mut rules=a.rules.clone();rules[0]=b'x';
        let b=edit_message(&a.header,&a.events,&actions,&rules,"ot_action_1","Nowy tekst").unwrap();
        let p=parsed_members(&b.header,&b.events,&b.actions,&b.rules).unwrap();
        assert_eq!(p.actions[1].value,Action::Message{text:"Nowy tekst".into(),image:"portrait.bmp".into(),title:"Kapitan".into()});
        assert_eq!(b.rules,rules);assert_eq!(b.events,a.events);
        assert_eq!(editable_timers(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_delay_1".into(),15)]);
        let c=edit_timer(&b.header,&b.events,&b.actions,&b.rules,"ot_delay_1",30).unwrap();
        assert_eq!(parsed_members(&c.header,&c.events,&c.actions,&c.rules).unwrap().actions[0].value,Action::Delay("30000".into()));
        assert_eq!(c.rules,rules);
    }
    #[test]
    fn editor_trigger_edit_message(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())}).unwrap();
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::Destroyed(123),action:TriggerAction::Win(4)}).unwrap();
        assert_eq!(editable_messages(&b.header,&b.events,&b.actions,&b.rules).unwrap(),vec![("ot_action_1".into(),"Witaj".into())]);
        let c=edit_message(&b.header,&b.events,&b.actions,&b.rules,"ot_action_1",&"a".repeat(500)).unwrap();
        assert_eq!(c.events,b.events);assert_eq!(c.rules,b.rules);
        assert!(c.actions.ends_with(&b.actions[a.actions.len()..]));
        assert_eq!(&c.header[..18],&b.header[..18]);assert_eq!(&c.header[20..],&b.header[20..]);
        assert_eq!(editable_messages(&c.header,&c.events,&c.actions,&c.rules).unwrap()[0].1,"a".repeat(500));
        assert!(edit_message(&b.header,&b.events,&b.actions,&b.rules,"ot_action_2","x").is_err());
        assert!(edit_message(&b.header,&b.events,&b.actions,&b.rules,"ot_action_1"," ").is_err());
    }
    #[test]
    fn editor_trigger_native_records(){
        let h=vec![0;1570];
        let a=append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())}).unwrap();
        assert_eq!(script::counts(&a.header)[..3],[1,1,0]);
        let b=append(&a.header,&a.events,&a.actions,&a.rules,&Trigger{when:TriggerWhen::Destroyed(123),action:TriggerAction::Win(4)}).unwrap();
        assert_eq!(script::counts(&b.header)[..3],[2,2,1]);
        assert!(b.actions.starts_with(&a.actions)&&b.rules.starts_with(&a.rules));
        let p=Script::parse(script::counts(&b.header),&b.events,&b.actions,&b.rules).unwrap();
        assert_eq!(p.actions[1].value,Action::Win(8,String::new()));
        assert_eq!(p.rules[0].condition,"1");
        assert_eq!(p.rules[1].condition,p.events[0].name);
        assert!(matches!(&p.events[0].value,Event::Destroyed(s) if s.ids==[123]&&s.all&&!s.by_class));
        assert!(append(&h,&[],&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Win(0)}).is_err());
        assert!(append(&h,b"tail",&[],&[],&Trigger{when:TriggerWhen::Start,action:TriggerAction::Lose(1)}).is_err());
    }
}
