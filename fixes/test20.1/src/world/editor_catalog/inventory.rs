//! OpenTzar-only, versioned initial inventory member. Native object IDs
//! are preserved; no undocumented WMP flag or byte is repurposed.
use crate::{world::{self,MissionWorld,MapObject},Result};
use std::collections::{BTreeMap,BTreeSet};
pub const SUFFIX:&str="otinventory";
pub const MAX_PAIRS:usize=4096;
const MAGIC:&[u8;8]=b"OTINV1\0\0";
pub fn encode(pairs:&[[u16;2]])->Result<Vec<u8>>{
    if pairs.len()>MAX_PAIRS{return Err("Za dużo przedmiotów startowych".into());}
    let mut items=BTreeSet::new();
    if pairs.iter().any(|&[h,i]|h==0||i==0||h==i||!items.insert(i)){return Err("Nieprawidłowe lub powtórzone ID wyposażenia".into());}
    let mut out=MAGIC.to_vec();out.extend((pairs.len()as u32).to_le_bytes());
    for pair in pairs{for id in pair{out.extend(id.to_le_bytes());}}
    Ok(out)
}
pub fn decode(bytes:&[u8])->Result<Vec<[u16;2]>>{
    if bytes.len()<12||&bytes[..8]!=MAGIC{return Err("Nieobsługiwana wersja wyposażenia OpenTzara".into());}
    let n=u32::from_le_bytes(bytes[8..12].try_into().unwrap())as usize;
    if n>MAX_PAIRS||bytes.len()!=12+n*4{return Err("Uszkodzony rekord wyposażenia startowego".into());}
    let pairs=bytes[12..].chunks_exact(4).map(|p|[u16::from_le_bytes([p[0],p[1]]),u16::from_le_bytes([p[2],p[3]])]).collect::<Vec<_>>();
    encode(&pairs)?;Ok(pairs)
}
pub fn item(o:&MapObject)->bool{
    matches!(o.class,world::class::ITEM_PLUSPLUS|world::class::ITEM_HEALTH|world::class::ITEM_MAGIC)&&o.owner==0&&o.flags==0&&o.selectable()
}
pub fn resolve(m:&MissionWorld,pairs:&[[u16;2]])->Result<Vec<[usize;2]>>{
    encode(pairs)?;
    let mut ids=BTreeMap::new();
    for (i,o) in m.objects.iter().enumerate(){if ids.insert(o.id,Some(i)).is_some(){ids.insert(o.id,None);}}
    let mut out=Vec::new();
    for &[h,j] in pairs{
        let h=ids.get(&h).copied().flatten().ok_or("Brak jednoznacznego ID jednostki")?;
        let j=ids.get(&j).copied().flatten().ok_or("Brak jednoznacznego ID przedmiotu")?;
        let o=&m.objects[h];
        if !world::class::is_unit(o.class)||!o.selectable()||!(1..=8).contains(&o.owner)||!item(&m.objects[j]){
            return Err("Wyposażenie wymaga istniejącej jednostki i niezależnego przedmiotu".into());
        }
        out.push([h,j]);
    }
    Ok(out)
}
pub fn read(c:&crate::hpfs::Container,grid:&crate::map::MapGrid,m:&MissionWorld)->Result<Vec<[u16;2]>>{
    let name=format!("{}.{}",grid.name,SUFFIX).replace('\\',"/");
    if !c.entries.iter().any(|e|e.name.replace('\\',"/").eq_ignore_ascii_case(&name)){return Ok(vec![]);}
    let pairs=decode(&c.get(&name)?)?;resolve(m,&pairs)?;Ok(pairs)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_inventory_codec(){
        let pairs=[[1,4],[1,5],[2,6]];
        assert_eq!(decode(&encode(&pairs).unwrap()).unwrap(),pairs);
        assert!(encode(&[[1,4],[2,4]]).is_err());
        assert!(encode(&[[1,1]]).is_err());
        let mut bad=encode(&pairs).unwrap();bad.push(0);assert!(decode(&bad).is_err());
        assert!(decode(b"OTINV2\0\0\0\0\0\0").is_err());
    }
}
