//! DEV02: create candidate WMP records using the exact runtime constructor.
//! These are not certified production templates until real engine roundtrips
//! and individual class behavior have been checked.
use super::{class_catalog, selectable_nations, records::Record, ClassKind};
use crate::world::{self, class, MapObject, ObjectLibrary, MissionWorld};
use std::collections::BTreeSet;

type EditResult<T> = Result<T, &'static str>;

/// Explicitly limit DEV02 to the common record layout. Special geometry,
/// ships, items and spell/campaign state are not guessed.
fn supported_layout(c: usize) -> bool {
    matches!(c, class::PEON | class::CASTLE | class::BARRACK | class::LUMBER |
        class::HOUSE | class::FARM | class::STORAGE | class::MARKET |
        class::TRIBAL | class::SLINGER | class::SHIELDMAN | class::RIDER |
        class::LANCER | class::RETAINER | class::HEAVYHORSE | class::JAVELIN |
        class::WATCHER)
}
fn code(c: usize) -> EditResult<u32> {
    let (group,base) = match c {
        1..=2 => (2,1),
        3..=38 => (3,3),
        39..=43 => (4,39),
        44..=73 => (5,44),
        74.. => (6,74),
        _ => return Err("unsupported class"),
    };
    if c >= world::CLASSES.len() { return Err("unknown class"); }
    Ok((group << 16) | (c-base) as u32)
}
fn from_runtime(o: &MapObject) -> EditResult<Record> {
    if !supported_layout(o.class) || o.data.len()!=56 || o.flags!=0 ||
        o.health==0 || o.health!=o.max_health || o.id==0 ||
        o.id>=0xfc17 || !(1..=8).contains(&o.owner) ||
        !o.name.is_empty() || !o.custom_image.is_empty() ||
        !o.subtitle.is_empty() || !o.portrait.is_empty() || !o.portrait_large.is_empty() ||
        o.mole!=0 || o.control!=[0;8] || o.sight!=[0;8] {
        return Err("unsupported runtime template");
    }
    let p=&o.data;
    let word=|i:usize| u16::from_le_bytes([p[i],p[i+1]]);
    if word(0)!=56 || word(2) as usize!=class::stored_base(o.class) ||
        p[4..8]!=[0;4] || word(8)!=o.x || word(10)!=o.y ||
        p[12]!=o.owner || p[13]!=o.civilization || word(14)!=o.id ||
        word(16)!=o.variant || word(18)!=o.health || word(20)!=o.max_health {
        return Err("runtime fields differ from serialized payload");
    }
    // Preserve all constructor data. Marker zero matches the actual
    // peasant fixture; other supported classes still need runtime checks.
    let r=Record {marker:0,code:code(o.class)?,payload:p.clone()};
    r.validate()?;
    Ok(r)
}
/// Constructor-backed candidates, not an unrestricted mod registry.
/// The caller provides authoritative nation/class availability; generic
/// renderer fallback must never make a foreign class placeable.
pub fn candidate_palette(lib:&ObjectLibrary,nation:u8,
    allowed:impl Fn(u8,usize)->bool) -> Vec<(usize,String)> {
    if !selectable_nations().contains(&nation) { return Vec::new(); }
    class_catalog().into_iter()
        .filter(|e| supported_layout(e.id) && allowed(nation,e.id) &&
            matches!(e.kind,ClassKind::Unit|ClassKind::Building))
        .filter_map(|e| {
            let o=super::preview_object(lib,e.id,nation, &allowed).ok()?;
            if !lib.attributes.lists(&o) || from_runtime(&o).is_err() ||
                lib.final_image(&o).is_none() { return None; }
            Some((e.id,lib.class_label(&o)))
        }).collect()
}
/// Use live game attributes and a fresh engine ID, not cloned peasant HP.
/// Placement/terrain and native record validation are caller duties.
pub fn create_candidate(lib:&ObjectLibrary,mission:&MissionWorld,owner:u8,
    class_id:usize,cell:[u16;2],allowed:impl Fn(u8,usize)->bool) -> EditResult<(MapObject,Record)> {
    if mission.simulation.is_some() || !(1..=8).contains(&owner) ||
        !supported_layout(class_id) { return Err("unsupported placement"); }
    let kingdom=mission.kingdoms.get(owner as usize-1).ok_or("missing kingdom")?;
    let nation=kingdom.civilization;
    if !kingdom.active || !selectable_nations().contains(&nation) ||
        !allowed(nation,class_id) || !lib.objects.contains_key(world::CLASSES[class_id]){
        return Err("class or nation unavailable");
    }
    let mut ids:BTreeSet<_>=mission.objects.iter().map(|o|o.id).collect();
    let first=ids.iter().copied().filter(|&id|id<0xfc17).max().unwrap_or(0).saturating_add(1);
    let o=world::starting::new_object(&mut ids,first,class_id,owner,nation,cell,lib)
        .map_err(|_|"game constructor rejected placement")?;
    // The catalog can return default statistics for an absent class.
    // Refuse to turn those defaults into a native map template.
    if !lib.attributes.lists(&o) || lib.final_image(&o).is_none(){
        return Err("missing class attributes or image definition");
    }
    let r=from_runtime(&o)?;
    Ok((o,r))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_constructor_record_fields() {
        let mut p=vec![0;56];
        for (i,v) in [(0,56u16),(2,class::TRIBAL as u16),(8,7),(10,9),(14,3),
            (18,125),(20,125),(22,18),(24,4)] {
            p[i..i+2].copy_from_slice(&v.to_le_bytes());
        }
        p[12]=1;p[13]=4;p[26]=6;
        let mut o=MapObject{class:class::TRIBAL,id:3,x:7,y:9,owner:1,civilization:4,
            health:125,max_health:125,data:p.clone(),..Default::default()};
        let r=from_runtime(&o).unwrap();
        assert_eq!(r.class().unwrap(),class::TRIBAL);
        assert_eq!(r.payload,p);
        o.health=50;
        assert!(from_runtime(&o).is_err());
        assert_eq!(code(class::CASTLE).unwrap(),5<<16);
        assert_eq!(code(class::PEON).unwrap(),2<<16);
        assert!(code(world::CLASSES.len()).is_err());
    }
}
