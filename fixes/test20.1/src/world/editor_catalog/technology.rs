//! Native per-kingdom technology lists. Preserve unedited rows byte-for-byte.
use super::hpfs;
use crate::{assets::{legacy_bytes,legacy_text},map::MapGrid,world::{MissionWorld,KingdomRules},Result};
use std::collections::{BTreeMap,BTreeSet};

pub const SUFFIXES:[&str;5]=["forbidden.buildings","forbidden.units","forbidden.researches","forbidden.upgrades","initial.researches"];
pub const LABELS:[&str;5]=["Zakazane budynki","Zakazane jednostki","Zakazane badania","Zakazane ulepszenia","Badania ukończone na starcie"];
pub type Lists=[[Vec<String>;8];5];
fn key(grid:&MapGrid,suffix:&str)->Vec<u8>{format!("{}.{suffix}",grid.name).replace('\\',"/").to_ascii_lowercase().chars().map(|c|c as u8).collect()}
fn field(r:&KingdomRules,k:usize)->&[String]{match k{0=>&r.forbidden_buildings,1=>&r.forbidden_units,2=>&r.forbidden_researches,3=>&r.forbidden_upgrades,_=>&r.initial_researches}}
fn decode(raw:&[u8])->Result<([Vec<String>;8],[std::ops::Range<usize>;8])>{
    let mut at=0;let mut rows=std::array::from_fn(|_|Vec::new());let mut ranges=std::array::from_fn(|_|0..0);
    for i in 0..8{
        let start=at;
        loop{
            let tail=raw.get(at..).ok_or("Niepełna lista technologii")?;
            let n=tail.iter().position(|&b|b==0).ok_or("Niepełna nazwa technologii")?;
            at+=n+1;
            if n==0{break;}
            rows[i].push(legacy_text(&tail[..n]).trim().to_ascii_lowercase());
        }
        ranges[i]=start..at;
    }
    if at!=raw.len(){return Err("Nierozpoznane dane za listami technologii; edycja zablokowana".into());}
    Ok((rows,ranges))
}
pub fn valid_name(name:&str)->bool{
    !name.is_empty()&&name.len()<=127&&name.trim()==name&&name==name.to_ascii_lowercase()&&
        !name.chars().any(|c|c.is_control())&&legacy_text(&legacy_bytes(name))==name
}
fn member<'a>(a:&'a hpfs::Archive,k:&[u8])->&'a [u8]{
    a.files.get(k).map(|m|m.data.as_slice()).unwrap_or(&[0;8])
}
/// Save verification uses decoded fields even for an original WMP whose
/// technology members have an unknown tail and must remain read-only.
pub fn same_rules(a:&MissionWorld,b:&MissionWorld)->bool{
    a.rules.len()==b.rules.len()&&a.rules.iter().zip(&b.rules).all(|(a,b)|(0..5).all(|i|field(a,i)==field(b,i)))
}
pub fn read(a:&hpfs::Archive,g:&MapGrid,m:&MissionWorld)->Result<Lists>{
    if m.rules.len()!=8{return Err("Nieprawidłowa liczba list królestw".into());}
    let mut lists:Lists=std::array::from_fn(|_|std::array::from_fn(|_|Vec::new()));
    for (i,suffix) in SUFFIXES.iter().enumerate(){
        let (rows,_)=decode(member(a,&key(g,suffix)))?;
        for (r,row) in m.rules.iter().zip(&rows){if field(r,i)!=row.as_slice(){return Err("Listy różnią się od odczytu silnika".into());}}
        lists[i]=rows;
    }
    Ok(lists)
}
pub fn changes(a:&hpfs::Archive,g:&MapGrid,m:&MissionWorld,player:u8,lists:&Lists)->Result<BTreeMap<Vec<u8>,Vec<u8>>>{
    if !(1..=8).contains(&player){return Err("Nieprawidłowy gracz".into());}
    let p=player as usize-1;let old=read(a,g,m)?;
    let mut result=BTreeMap::new();
    for i in 0..5{
        for j in 0..8{if j!=p&&lists[i][j]!=old[i][j]{return Err("Zmiana innego królestwa niedozwolona".into());}}
        if lists[i][p]==old[i][p]{continue;}
        let row=&lists[i][p];
        if row.len()>2048||row.iter().any(|n|!valid_name(n))||row.iter().collect::<BTreeSet<_>>().len()!=row.len(){return Err("Nieprawidłowa lub powtórzona nazwa technologii".into());}
        let k=key(g,SUFFIXES[i]);let raw=member(a,&k);
        let (_,ranges)=decode(raw)?;
        let mut next=Vec::new();
        for (j,range) in ranges.into_iter().enumerate(){
            if j==p{for name in row{next.extend(legacy_bytes(name));next.push(0);}next.push(0);}
            else{next.extend(&raw[range]);}
        }
        if decode(&next)?.0!=lists[i]{return Err("Kontrola kodowania listy nieudana".into());}
        result.insert(k,next);
    }
    Ok(result)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{newmap,workspace::Workspace};
    #[test]
    fn editor_scenario_technology_roundtrip(){
        let raw=newmap::create(64,"grass").unwrap();
        let mut w=Workspace::open(raw.clone()).unwrap();
        let mut lists=w.technology_lists().unwrap();
        lists[0][0].push("barracks".into());
        lists[1][0].push("peon".into());
        lists[2][0].push("test_research".into());
        lists[3][0].push("test_upgrade".into());
        lists[4][0].push("test_known".into());
        let next=w.propose_technology(1,&lists).unwrap();
        assert!(crate::gameplay::forbidden(&next.mission.rules[0],"PEON"));
        assert!(!crate::gameplay::forbidden(&next.mission.rules[1],"peon"));
        assert_eq!(next.mission.rules[0].initial_researches,vec!["test_known"]);
        w.commit(next);assert_eq!(w.technology_lists().unwrap(),lists);
        let mut bad=lists.clone();bad[0][1].push("other".into());
        assert!(w.propose_technology(1,&bad).is_err());
        let before=w.state.bytes.clone();
        let mut lists=w.technology_lists().unwrap();lists[1][1].push("peon".into());
        let next=w.propose_technology(2,&lists).unwrap();w.commit(next);
        assert_eq!(w.technology_lists().unwrap(),lists);
        let undo=w.undo_preview().unwrap().unwrap();w.commit_undo(undo);assert_eq!(w.state.bytes,before);
        let undo=w.undo_preview().unwrap().unwrap();w.commit_undo(undo);assert_eq!(w.state.bytes,raw);
    }
    #[test]
    fn editor_scenario_technology_preserves_scripts_and_save(){
        use super::super::triggers::{Trigger,TriggerWhen,TriggerAction};
        let raw=newmap::create(64,"grass").unwrap();
        let mut w=Workspace::open(raw).unwrap();
        let next=w.propose_trigger(&Trigger{when:TriggerWhen::After(20),action:TriggerAction::Message("Alarm".into())}).unwrap();
        w.commit(next);
        let before=w.state.mission.script.clone();
        let mut lists=w.technology_lists().unwrap();lists[1][0].push("peon".into());
        let next=w.propose_technology(1,&lists).unwrap();w.commit(next);
        assert_eq!(w.state.mission.script,before);
        let path=std::env::temp_dir().join(format!("ot-tech-test-{}.wmp",std::process::id()));
        let _=std::fs::remove_file(&path);
        w.save_as(&path).unwrap();
        let reopened=Workspace::open(std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(reopened.technology_lists().unwrap(),lists);
        assert_eq!(reopened.state.mission.script,before);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn editor_scenario_technology_strict_rows(){
        assert!(decode(&[0;7]).is_err());assert!(decode(&[0;9]).is_err());
        assert!(!valid_name("a\0b"));assert!(!valid_name(" A"));assert!(valid_name("long bow"));
        let mut raw=b" Peon \0\0".to_vec();raw.extend([0;7]);
        let (rows,ranges)=decode(&raw).unwrap();assert_eq!(rows[0],vec!["peon"]);assert_eq!(&raw[ranges[0].clone()],b" Peon \0\0");
    }
}
