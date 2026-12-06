//! Native computer-player settings in the 152-byte kingdom record.
use crate::{assets::{legacy_bytes,legacy_text},world::MissionWorld,Result};
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Settings{
    pub computer:bool,
    pub mode:u8,
    pub script:String,
}
pub fn same_ai(a:&MissionWorld,b:&MissionWorld)->bool{
    a.kingdoms.len()==b.kingdoms.len()&&a.kingdoms.iter().zip(&b.kingdoms).all(|(a,b)|a.computer==b.computer&&a.ai_mode==b.ai_mode&&a.ai_script==b.ai_script)
}
fn row(bytes:&[u8],player:u8)->Result<&[u8]>{
    if bytes.len()!=8*152||!(1..=8).contains(&player){return Err("Nieprawidłowy rekord królestwa".into());}
    Ok(&bytes[(player as usize-1)*152..player as usize*152])
}
pub fn read(bytes:&[u8],m:&MissionWorld,player:u8)->Result<Settings>{
    let p=row(bytes,player)?;
    let k=m.kingdoms.get(player as usize-1).ok_or("Brak królestwa")?;
    if p[122]>2||p[121]&!3!=0{return Err("Nieznany tryb AI; rekord pozostaje chroniony".into());}
    let value=Settings{computer:p[122]!=0,mode:if p[122]==2{0}else{p[121]},script:k.ai_script.clone()};
    if value.computer!=k.computer||value.mode!=k.ai_mode{return Err("Ustawienia AI różnią się od odczytu silnika".into());}
    Ok(value)
}
/// New names must refer to an AIS file in the installed AI directory.
pub fn valid_script(name:&str)->bool{
    if name.is_empty(){return true;}
    if name.len()>31||name.trim()!=name||!name.is_ascii()||name.bytes().any(|b|b.is_ascii_control()){return false;}
    let normalized=name.replace('\\',"/");
    let leaf=if normalized.to_ascii_lowercase().starts_with("data/ai/"){&normalized[8..]}else{normalized.as_str()};
    !leaf.is_empty()&&!leaf.contains('/')&&leaf.to_ascii_lowercase().ends_with(".ais")&&
        leaf.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.'|b' '))&&
        !leaf.starts_with('.')&&!leaf.contains("..")&&legacy_text(&legacy_bytes(name))==name
}
pub fn patch(bytes:&[u8],m:&MissionWorld,player:u8,value:&Settings)->Result<Vec<u8>>{
    let old=read(bytes,m,player)?;
    if !m.kingdoms[player as usize-1].active{return Err("Wybierz aktywne królestwo".into());}
    if value.mode>3||!value.computer&&value.mode!=0{return Err("Nieprawidłowy tryb AI".into());}
    if &old==value{return Ok(bytes.to_vec());}
    if value.script!=old.script&&!valid_script(&value.script){return Err("Nieprawidłowa nazwa pliku AIS".into());}
    let mut next=bytes.to_vec();let p=&mut next[(player as usize-1)*152..player as usize*152];
    if value.script!=old.script{
        let name=legacy_bytes(&value.script);
        p[89..121].fill(0);p[89..89+name.len()].copy_from_slice(&name);
    }
    if value.computer!=old.computer||value.mode!=old.mode{
        p[121]=value.mode;p[122]=u8::from(value.computer);
    }
    Ok(next)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{newmap,workspace::Workspace,triggers::{Trigger,TriggerWhen,TriggerAction}};
    #[test]
    fn editor_scenario_ai_roundtrip(){
        let raw=newmap::create(64,"grass").unwrap();
        let mut w=Workspace::open(raw).unwrap();
        let next=w.propose_trigger(&Trigger{when:TriggerWhen::After(20),action:TriggerAction::Message("Alarm".into())}).unwrap();
        w.commit(next);
        let mut lists=w.technology_lists().unwrap();lists[1][0].push("peon".into());
        let next=w.propose_technology(1,&lists).unwrap();w.commit(next);
        let before=w.state.bytes.clone();
        let old=w.ai_settings(2).unwrap();
        let settings=Settings{computer:true,mode:1,script:"War.ais".into()};
        let next=w.propose_ai(2,&settings).unwrap();
        assert_eq!(next.mission.kingdoms[1].ai_mode,1);
        assert!(next.mission.kingdoms[1].computer);
        w.commit(next);
        assert_eq!(w.ai_settings(2).unwrap(),settings);
        assert_eq!(w.technology_lists().unwrap(),lists);
        assert!(w.propose_ai(2,&Settings{mode:4,..settings.clone()}).is_err());
        assert!(w.propose_ai(2,&Settings{computer:false,mode:1,..settings.clone()}).is_err());
        assert!(w.propose_ai(2,&Settings{script:"../bad.ais".into(),..settings.clone()}).is_err());
        let next=w.propose_ai(2,&Settings{computer:true,mode:2,script:"War.ais".into()}).unwrap();
        w.commit(next);
        let next=w.propose_ai(2,&Settings{computer:true,mode:0,script:"War.ais".into()}).unwrap();w.commit(next);
        assert_eq!(w.ai_settings(2).unwrap().mode,0);
        let next=w.propose_ai(2,&Settings{computer:false,mode:0,script:String::new()}).unwrap();w.commit(next);
        assert!(!w.ai_settings(2).unwrap().computer);
        for _ in 0..4{let undo=w.undo_preview().unwrap().unwrap();w.commit_undo(undo);}
        assert_eq!(w.state.bytes,before);assert_eq!(w.ai_settings(2).unwrap(),old);
    }
    #[test]
    fn editor_scenario_ai_script_names(){
        for n in ["","War.ais","DATA\\AI\\War.ais","data/ai/random.ais"]{assert!(valid_script(n),"{n}");}
        for n in ["../bad.ais","data/ai/../bad.ais","data/ai/sub/war.ais","bad.ai","C:\\war.ais","a\0b.ais",".war.ais"]{assert!(!valid_script(n),"{n}");}
    }
}
