//! Native object descriptions and initial unit levels.
use crate::{assets::{legacy_bytes,legacy_text},world::MapObject,Result};
use std::collections::BTreeSet;
pub const EXT_SIZE:usize=258;
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Identity{
    pub name:String,pub subtitle:String,pub portrait:String,pub portrait_large:String,
}
impl Identity{
    pub fn from_object(o:&MapObject)->Self{
        Self{name:o.name.clone(),subtitle:o.subtitle.clone(),portrait:o.portrait.clone(),portrait_large:o.portrait_large.clone()}
    }
}
fn string(p:&[u8])->String{legacy_text(p.split(|&v|v==0).next().unwrap_or(&[])).trim().to_owned()}
fn field(p:&mut [u8],value:&str)->Result<()>{
    let b=legacy_bytes(value);
    if value.trim()!=value||value.chars().any(|c|c.is_control())||b.len()>=p.len()||legacy_text(&b)!=value{
        return Err("Tekst za długi lub niedostępny w kodowaniu Tzara".into());
    }
    if string(p)!=value{p.fill(0);p[..b.len()].copy_from_slice(&b);}
    Ok(())
}
pub fn read(raw:&[u8],id:u16)->Result<Identity>{
    if raw.len()%EXT_SIZE!=0||id==0{return Err("Nieprawidłowe rozszerzenia obiektów".into());}
    let mut ids=BTreeSet::new();let mut result=Identity::default();
    for p in raw.chunks_exact(EXT_SIZE){
        let key=u16::from_le_bytes([p[0],p[1]]);
        if key==0||!ids.insert(key){return Err("Niejednoznaczne ID rozszerzenia".into());}
        if key==id{result=Identity{name:string(&p[2..34]),subtitle:string(&p[34..66]),portrait:string(&p[66..130]),portrait_large:string(&p[130..194])};}
    }
    Ok(result)
}
pub fn patch(raw:&[u8],id:u16,value:&Identity)->Result<Vec<u8>>{
    let old=read(raw,id)?;
    if &old==value{return Ok(raw.to_vec());}
    let mut out=raw.to_vec();
    // Clearing all known fields removes only a fully understood record;
    // a foreign extension tail must remain byte-identical.
    if value==&Identity::default(){
        if let Some(i)=raw.chunks_exact(EXT_SIZE).position(|p|u16::from_le_bytes([p[0],p[1]])==id&&p[194..].iter().all(|&b|b==0)){
            out.drain(i*EXT_SIZE..(i+1)*EXT_SIZE);return Ok(out);
        }
    }
    let at=out.chunks_exact(EXT_SIZE).position(|p|u16::from_le_bytes([p[0],p[1]])==id).map(|i|i*EXT_SIZE).unwrap_or(out.len());
    if at==out.len(){out.resize(at+EXT_SIZE,0);out[at..at+2].copy_from_slice(&id.to_le_bytes());}
    let p=&mut out[at..at+EXT_SIZE];
    field(&mut p[2..34],&value.name)?;field(&mut p[34..66],&value.subtitle)?;
    field(&mut p[66..130],&value.portrait)?;field(&mut p[130..194],&value.portrait_large)?;
    if read(&out,id)?!=*value{return Err("Kontrola opisu nieudana".into());}
    Ok(out)
}
pub fn same_identity(a:&MapObject,b:&MapObject)->bool{
    a.name==b.name&&a.subtitle==b.subtitle&&a.portrait==b.portrait&&a.portrait_large==b.portrait_large
}
/// The three independently stored bonuses of a ground equipment item.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Equipment{pub melee:u8,pub ranged:u8,pub defence:u16}
pub fn equipment(p:&[u8])->Result<Equipment>{
    if p.len()!=0x6a||p[..2]!=0x6au16.to_le_bytes(){return Err("Nieobsługiwany rekord wyposażenia".into());}
    Ok(Equipment{melee:p[0x16],ranged:p[0x17],defence:u16::from_le_bytes([p[0x18],p[0x19]])})
}
pub fn patch_equipment(p:&mut [u8],value:Equipment)->Result<()>{
    equipment(p)?;
    p[0x16]=value.melee;p[0x17]=value.ranged;
    p[0x18..0x1a].copy_from_slice(&value.defence.to_le_bytes());
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_hero_equipment_fields(){
        let mut p=vec![0u8;0x6a];p[..2].copy_from_slice(&0x6au16.to_le_bytes());p[56..62].copy_from_slice(b"sword1");
        let before=p.clone();let value=Equipment{melee:20,ranged:15,defence:25};
        patch_equipment(&mut p,value).unwrap();assert_eq!(equipment(&p).unwrap(),value);
        assert_eq!(&p[..0x16],&before[..0x16]);assert_eq!(&p[0x1a..],&before[0x1a..]);
        assert!(equipment(&p[..56]).is_err());
    }
    #[test]
    fn editor_hero_extension_preserves_unknown_tail(){
        let mut raw=vec![0;EXT_SIZE];raw[..2].copy_from_slice(&7u16.to_le_bytes());raw[194..].fill(0xa5);
        let value=Identity{name:"Weles".into(),subtitle:"Strażnik".into(),portrait:"USERweles.bmp".into(),portrait_large:"USERweles96.bmp".into()};
        let next=patch(&raw,7,&value).unwrap();
        assert_eq!(read(&next,7).unwrap(),value);assert_eq!(&next[194..],&raw[194..]);
        let twice=patch(&next,8,&Identity{name:"Drugi".into(),..Default::default()}).unwrap();
        assert_eq!(&twice[..EXT_SIZE],&next);
        assert!(patch(&next,7,&Identity{name:"a".repeat(32),..Default::default()}).is_err());
        assert!(read(&[0;1],7).is_err());
    }
}
