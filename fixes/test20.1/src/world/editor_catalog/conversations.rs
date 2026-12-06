//! Native linear conversations. Preserve the existing conversation file
//! exactly apart from its count and the newly appended record.
use crate::{assets::{legacy_bytes,legacy_text},dialogue,Result};
use super::triggers::{valid_conversation_name,validate_message};
#[derive(Clone,Debug)]
pub struct Line{pub speaker:u16,pub text:String}
fn string(s:&str)->Result<Vec<u8>>{
    if s.contains('\0'){return Err("Niedozwolony znak w dialogu".into());}
    let mut b=legacy_bytes(s);if legacy_text(&b)!=s{return Err("Kodowanie dialogu niedostępne".into());}
    b.push(0);Ok(b)
}
/// Check exact record boundaries, including fields ignored by the reader.
struct PhraseRecord{index:u16,speaker:std::ops::Range<usize>,text:std::ops::Range<usize>,links:std::ops::Range<usize>}
struct TalkRecord{name:String,phrases:Vec<PhraseRecord>}
fn records(raw:&[u8])->Result<Vec<TalkRecord>>{
    if raw.is_empty(){return Ok(Vec::new());}
    let mut result=Vec::new();
    let mut at=0usize;
    fn word(raw:&[u8],at:&mut usize)->Result<u16>{
        let p=raw.get(*at..*at+2).ok_or("Niepełny dialog")?;*at+=2;Ok(u16::from_le_bytes([p[0],p[1]]))
    }
    fn skip_string(raw:&[u8],at:&mut usize)->Result<()>{
        *at+=raw.get(*at..).and_then(|b|b.iter().position(|&b|b==0)).ok_or("Niepełny tekst dialogu")?+1;Ok(())
    }
    let count=word(raw,&mut at)?;
    for _ in 0..count{
        let start=at;skip_string(raw,&mut at)?;
        let name=legacy_text(&raw[start..at-1]);
        let phrases=word(raw,&mut at)?;
        let mut list=Vec::new();
        for _ in 0..phrases{
            let index=word(raw,&mut at)?;
            let speaker=at..at+2;word(raw,&mut at)?;
            raw.get(at).ok_or("Niepełna fraza")?;at+=1;
            for _ in 0..5{skip_string(raw,&mut at)?;}
            let start=at;skip_string(raw,&mut at)?;let text=start..at;
            let start=at;let n=word(raw,&mut at)? as usize*2;
            raw.get(at..at+n).ok_or("Niepełne połączenie fraz")?;at+=n;
            list.push(PhraseRecord{index,speaker,text,links:start..at});
        }
        result.push(TalkRecord{name,phrases:list});
    }
    if at!=raw.len(){return Err("Nieznana końcówka pliku rozmów".into());}
    Ok(result)
}
fn complete(raw:&[u8])->Result<()>{records(raw).map(|_|())}
#[derive(Clone,Debug)]
pub enum PhraseEdit{Text(String),Speaker(u16),Links(Vec<u16>)}
/// Patch only a single native field, without reserializing ignored fields
/// (conditions, actions, voice, internal names) or other conversations.
pub fn edit(raw:&[u8],name:&str,index:u16,change:&PhraseEdit)->Result<Vec<u8>>{
    use std::collections::BTreeSet;
    let talks=records(raw)?;
    let mut found=talks.iter().filter(|t|t.name.eq_ignore_ascii_case(name));
    let talk=found.next().ok_or("Brak rozmowy")?;
    if found.next().is_some(){return Err("Powtórzona nazwa rozmowy".into());}
    let ids=talk.phrases.iter().map(|p|p.index).collect::<BTreeSet<_>>();
    if ids.len()!=talk.phrases.len(){return Err("Powtórzone ID fraz".into());}
    let p=talk.phrases.iter().find(|p|p.index==index).ok_or("Brak frazy")?;
    let (range,bytes)=match change{
        PhraseEdit::Text(value)=>{
            let value=validate_message(value)?;
            if value.contains('\r'){return Err("Użyj standardowych końców linii".into());}
            (p.text.clone(),string(value)?)
        }
        PhraseEdit::Speaker(id) if *id!=0=>(p.speaker.clone(),id.to_le_bytes().to_vec()),
        PhraseEdit::Speaker(_)=>return Err("Nieprawidłowy rozmówca".into()),
        PhraseEdit::Links(links)=>{
            if links.len()>8||links.iter().any(|id|*id<=index||!ids.contains(id))||links.iter().copied().collect::<BTreeSet<_>>().len()!=links.len(){
                return Err("Wybierz do ośmiu różnych późniejszych fraz".into());
            }
            let mut b=(links.len()as u16).to_le_bytes().to_vec();
            for id in links{b.extend(id.to_le_bytes());}
            (p.links.clone(),b)
        }
    };
    let mut out=raw.to_vec();out.splice(range,bytes);
    complete(&out)?;
    let decoded=dialogue::parse(&out)?;
    let p=decoded.iter().find(|t|t.name.eq_ignore_ascii_case(name)).and_then(|t|t.phrases.iter().find(|p|p.index==index)).ok_or("Brak zmienionej frazy")?;
    let valid=match change{
        PhraseEdit::Text(value)=>p.text==value.trim(),
        PhraseEdit::Speaker(id)=>p.speaker==*id,
        PhraseEdit::Links(links)=>&p.next==links,
    };
    if !valid{return Err("Silnik nie potwierdził zmiany frazy".into());}
    Ok(out)
}
pub fn append(raw:&[u8],name:&str,lines:&[Line])->Result<Vec<u8>>{
    if !valid_conversation_name(name)||!(2..=32).contains(&lines.len()){return Err("Wymagana nazwa ASCII i 2–32 wypowiedzi".into());}
    complete(raw)?;
    let previous=dialogue::parse(if raw.is_empty(){&[0,0]}else{raw})?;
    if previous.iter().any(|c|c.name.eq_ignore_ascii_case(name)){return Err("Rozmowa już istnieje".into());}
    let count=u16::try_from(previous.len()+1)?;
    let mut out=if raw.is_empty(){vec![0,0]}else{raw.to_vec()};
    out[..2].copy_from_slice(&count.to_le_bytes());out.extend(string(name)?);
    out.extend((lines.len()as u16).to_le_bytes());
    for (i,line) in lines.iter().enumerate(){
        if line.speaker==0{return Err("Nieprawidłowy rozmówca".into());}
        let msg=validate_message(&line.text)?;
        if msg!=line.text||msg.contains('\r'){return Err("Nieprawidłowy tekst rozmowy".into());}
        out.extend((i as u16+1).to_le_bytes());out.extend(line.speaker.to_le_bytes());out.push(u8::from(i==0));
        // Phrase name, condition, action, unused field, voice.
        out.extend([0;5]);out.extend(string(msg)?);
        if i+1<lines.len(){out.extend(1u16.to_le_bytes());out.extend((i as u16+2).to_le_bytes());}
        else{out.extend(0u16.to_le_bytes());}
    }
    complete(&out)?;
    let parsed=dialogue::parse(&out)?;
    if parsed.len()!=count as usize{return Err("Silnik nie potwierdził liczby rozmów".into());}
    let c=parsed.last().ok_or("Brak rozmowy")?;
    if c.name!=name||c.phrases.len()!=lines.len()||c.phrases.iter().zip(lines).enumerate().any(|(i,(p,line))|
        p.index!=i as u16+1||p.speaker!=line.speaker||p.start!=(i==0)||p.text!=line.text||
        p.next!=if i+1<lines.len(){vec![i as u16+2]}else{vec![]}){
        return Err("Silnik nie potwierdził kolejności dialogu".into());
    }
    Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_event_dialogue_edit_and_branches(){
        let lines=(1..=4).map(|i|Line{speaker:i,text:format!("Linia {i}")}).collect::<Vec<_>>();
        let a=append(&[],"ot_talk_1",&lines).unwrap();
        let a=append(&a,"ot_talk_2",&lines).unwrap();
        let b=edit(&a,"ot_talk_1",1,&PhraseEdit::Links(vec![2,3])).unwrap();
        let c=edit(&b,"ot_talk_1",2,&PhraseEdit::Links(vec![4])).unwrap();
        let d=edit(&c,"ot_talk_1",3,&PhraseEdit::Text("Odmowa".into())).unwrap();
        let e=edit(&d,"ot_talk_1",3,&PhraseEdit::Speaker(1)).unwrap();
        let parsed=dialogue::parse(&e).unwrap();
        assert_eq!(parsed[0].phrases[0].next,vec![2,3]);
        assert_eq!(parsed[0].phrases[1].next,vec![4]);
        assert_eq!(parsed[0].phrases[2].text,"Odmowa");
        assert_eq!(parsed[0].phrases[2].speaker,1);
        assert!(edit(&e,"ot_talk_1",2,&PhraseEdit::Links(vec![1])).is_err());
        assert!(edit(&e,"ot_talk_1",1,&PhraseEdit::Links(vec![2,2])).is_err());
        assert!(edit(&e,"ot_talk_1",1,&PhraseEdit::Links(vec![9])).is_err());
        let original=dialogue::parse(&a).unwrap();
        assert_eq!(format!("{:?}",parsed[1]),format!("{:?}",original[1]));
    }
    #[test]
    fn editor_event_conversation_roundtrip(){
        let lines=[Line{speaker:1,text:"Witaj".into()},Line{speaker:2,text:"Ruszamy".into()}];
        let a=append(&[],"ot_talk_1",&lines).unwrap();
        let b=append(&a,"ot_talk_2",&lines).unwrap();
        assert_eq!(&b[2..a.len()],&a[2..]);
        assert_eq!(dialogue::parse(&b).unwrap().len(),2);
        assert!(append(&a,"ot_talk_1",&lines).is_err());
        let mut bad=a;bad.push(0);assert!(append(&bad,"ot_talk_3",&lines).is_err());
    }
}
