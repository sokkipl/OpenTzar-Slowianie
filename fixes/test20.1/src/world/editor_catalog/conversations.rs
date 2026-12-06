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
fn complete(raw:&[u8])->Result<()>{
    if raw.is_empty(){return Ok(());}
    let mut at=0usize;
    fn word(raw:&[u8],at:&mut usize)->Result<u16>{
        let p=raw.get(*at..*at+2).ok_or("Niepełny dialog")?;*at+=2;Ok(u16::from_le_bytes([p[0],p[1]]))
    }
    fn skip_string(raw:&[u8],at:&mut usize)->Result<()>{
        *at+=raw.get(*at..).and_then(|b|b.iter().position(|&b|b==0)).ok_or("Niepełny tekst dialogu")?+1;Ok(())
    }
    let count=word(raw,&mut at)?;
    for _ in 0..count{
        skip_string(raw,&mut at)?;let phrases=word(raw,&mut at)?;
        for _ in 0..phrases{
            raw.get(at..at+5).ok_or("Niepełna fraza")?;at+=5;
            for _ in 0..6{skip_string(raw,&mut at)?;}
            let n=word(raw,&mut at)? as usize*2;
            raw.get(at..at+n).ok_or("Niepełne połączenie fraz")?;at+=n;
        }
    }
    if at!=raw.len(){return Err("Nieznana końcówka pliku rozmów".into());}
    Ok(())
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
