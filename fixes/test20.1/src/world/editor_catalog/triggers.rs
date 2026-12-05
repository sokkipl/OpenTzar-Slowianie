//! Native WMP trigger records, restricted to fully understood runtime operations.
//! No changes to the interpreter. Existing scripts are preserved as raw bytes.
use crate::script::{self,Action,Event,Named,Rule,Script,Selector};
use std::collections::BTreeSet;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TriggerWhen{Start,Destroyed(u16)}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum TriggerAction{Message(String),Win(u8),Lose(u8)}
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
pub fn append(header:&[u8],events:&[u8],actions:&[u8],rules:&[u8],trigger:&Trigger)->Res<Members>{
    if header.len()<20{return Err("Niepełny nagłówek mapy".into());}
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
    let serial=(1..=65535).find(|i|["event","action","rule"].iter().all(|tag|!used.contains(&format!("ot_{tag}_{i}")))).ok_or("Brak wolnych nazw")?;
    let en=format!("ot_event_{serial}");let an=format!("ot_action_{serial}");let rn=format!("ot_rule_{serial}");
    let mut result=Members{header:header.to_vec(),events:events.to_vec(),actions:actions.to_vec(),rules:rules.to_vec()};
    let (condition,event_count,expected_event)=match trigger.when{
        TriggerWhen::Start=>("1".to_owned(),ne,None),
        TriggerWhen::Destroyed(id)=>{
            if id==0{return Err("Nie wybrano obiektu".into());}
            // Selector: explicit id list, all=true, one id, count string unused.
            let mut body=vec![0,0,0,0,0,0,1,0,1,0];
            body.extend(id.to_le_bytes());body.push(0);
            largest=largest.max(body.len());result.events.extend(record(&en,1001,&body)?);
            (en.clone(),ne.checked_add(1).ok_or("Za dużo zdarzeń")?,Some(Named{name:en,value:Event::Destroyed(Selector{all:true,ids:vec![id],..Default::default()})}))
        }
    };
    let (kind,body,expected_action)=match &trigger.action{
        TriggerAction::Message(message)=>{
            let message=validate_message(message)?;
            let mut body=text(message)?;body.extend(text("")?);body.extend(text("OpenTzar")?);
            (15,body,Action::Message{text:message.into(),image:String::new(),title:"OpenTzar".into()})
        }
        TriggerAction::Win(player)|TriggerAction::Lose(player)=>{
            if !(1..=8).contains(player){return Err("Nieprawidłowe królestwo".into());}
            let mask=1u16<<(*player-1);let mut body=mask.to_le_bytes().to_vec();body.push(0);
            if matches!(trigger.action,TriggerAction::Win(_)){(9,body,Action::Win(mask,String::new()))}
            else{(8,body,Action::Lose(mask,String::new()))}
        }
    };
    largest=largest.max(body.len());result.actions.extend(record(&an,kind,&body)?);
    let mut body=text(&condition)?;body.extend(text(&an)?);largest=largest.max(body.len());
    result.rules.extend(record(&rn,1,&body)?);
    let counts=[nr.checked_add(1).ok_or("Za dużo reguł")?,na.checked_add(1).ok_or("Za dużo akcji")?,event_count,largest as u16];
    for (i,n) in counts.iter().enumerate(){result.header[12+i*2..14+i*2].copy_from_slice(&n.to_le_bytes());}
    // Independently decode with the game parser and compare the entire script,
    // including the event selector, condition and all existing actions/rules.
    let mut expected=old;
    if let Some(event)=expected_event{expected.events.push(event);}
    expected.actions.push(Named{name:an.clone(),value:expected_action});
    expected.rules.push(Rule{name:rn,condition,actions:vec![an]});
    let actual=Script::parse(counts,&result.events,&result.actions,&result.rules)?;
    if actual!=expected{return Err("Interpreter nie potwierdził wyzwalacza".into());}
    Ok(result)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_trigger_message_validation(){
        assert_eq!(validate_message("  Witaj!  ").unwrap(),"Witaj!");
        assert!(validate_message("   ").is_err());
        assert!(validate_message("a\0b").is_err());
        assert!(validate_message("🙂").is_err());
        assert!(validate_message(&"x".repeat(501)).is_err());
        assert!(validate_message(&"x".repeat(500)).is_ok());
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
