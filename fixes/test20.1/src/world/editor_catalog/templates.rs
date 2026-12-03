//! DEV02: create candidate WMP records using the exact runtime constructor.
//! These are not certified production templates until real engine roundtrips
//! and individual class behavior have been checked.
use super::{class_catalog, selectable_nations, records::Record, ClassKind};
use crate::world::{self, class, MapObject, ObjectLibrary, MissionWorld};
use std::collections::BTreeSet;

type EditResult<T> = Result<T, &'static str>;

/// Registered units and buildings with a constructor-backed common payload.
/// Special geometry uses the same tail sizes as gameplay creation.
pub fn supported_layout(c: usize) -> bool {
    c < world::CLASSES.len() && (class::is_unit(c) ||
        (class::TOWER_STONE..=class::EVILCASTLE).contains(&c) ||
        c == class::DUMMY)
}
/// The editor exposes the engine's active class table and attribute rows.
/// The current engine has four registered nations; Slavic replacement classes
/// must not leak into the other nations through the shared attribute table.
pub fn nation_class_allowed(nation: u8, c: usize) -> bool {
    if !selectable_nations().contains(&nation) || !supported_layout(c) { return false; }
    if let Some(n) = world::mod_objects::active().nations.get(&nation) {
        return n.classes.contains(&c);
    }
    if (class::HEN..=class::WATCHER).contains(&c) { return nation == world::SLAVS; }
    if nation == world::SLAVS && [3,4,5,6,7,8,11,14,35].contains(&c) { return false; }
    true
}
fn has_geometry(c:usize)->bool {
    matches!(c,class::WALL_STONE|class::WALL_WOOD|class::GATE_STONE|class::GATE_WOOD|class::BRIDGE)
}
fn prepare_geometry(o:&mut MapObject,orientation:u8) {
    if has_geometry(o.class) {
        o.data.resize(64,0);
        if matches!(o.class,class::GATE_STONE|class::GATE_WOOD) {o.data[56]=orientation&3;}
        if o.class==class::BRIDGE {o.data[56]=orientation&1;}
    }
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
    if !supported_layout(o.class) || o.data.len()!=(if has_geometry(o.class) {64} else {56}) || o.flags!=0 ||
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
/// Editor presentation rules are deliberately separate from the record
/// importer and gameplay rules. Common attribute rows and renderer fallback
/// are not evidence that a foreign class belongs to a nation.
/// Slavs: native replacements, approved building art and shared essentials.
fn slavic_catalog_class(c:usize)->bool{
    if (class::HEN..=class::WATCHER).contains(&c){return true;}
    let Some(&name)=world::CLASSES.get(c)else{return false;};
    if class::is_unit(c){
        // Bear and wild animals also appear under Nature.
        return matches!(name,"peon"|"trader"|"mage"|"priest"|"catapult"|"hcatapult"|
            "ballista"|"galleon"|"hulk"|"cow"|"fishing_boat"|"bear");
    }
    crate::slavic_art::BuildingArt::for_class(name).is_some() ||
        matches!(name,"castle"|"magicworkshop"|"shipyard"|"tower_stone"|"tower_wood"|
            "wall_stone"|"wall_wood"|"gate_stone"|"gate_wood"|"field"|"bridge")
}
fn original_catalog_class(lib:&ObjectLibrary,nation:u8,c:usize)->bool{
    let Some(&name)=world::CLASSES.get(c)else{return false;};
    // These are exclusive to another civilization even if a common art or
    // attribute fallback exists. General classes still use actual INI data.
    let exclusive=match name{
        "carpet"|"jinn"|"mosque"|"magicworkshop"=>Some(2),
        "shaolinn"=>Some(3),
        _=>None,
    };
    if exclusive.is_some_and(|n|n!=nation){return false;}
    if has_geometry(c){return true;}
    let Some(def)=lib.objects.get(name)else{return false;};
    let has_picture=|section:&str|["image_idle","image"].iter().any(|key|
        def.get(section,key).is_some_and(|v|!v.trim().is_empty()));
    let section=world::civ_section(nation);
    if has_picture(section){return true;}
    // An explicitly nation-specific picture must never be reached via the
    // generic Euro/Arab/Asia fallback. A truly shared entry is accepted.
    has_picture("comm") && !["euro","arab","asia"].iter().any(|s|has_picture(s))
}
fn palette_class(lib:&ObjectLibrary,nation:u8,c:usize)->bool{
    if let Some(n) = world::mod_objects::active().nations.get(&nation) {
        return n.classes.contains(&c);
    }
    if nation==world::SLAVS{slavic_catalog_class(c)}else{original_catalog_class(lib,nation,c)}
}
/// Constructor-backed candidates, not an unrestricted mod registry.
/// The caller provides authoritative nation/class availability; generic
/// renderer fallback must never make a foreign class placeable.
pub fn candidate_palette(lib:&ObjectLibrary,nation:u8,
    allowed:impl Fn(u8,usize)->bool) -> Vec<(usize,String)> {
    if !selectable_nations().contains(&nation) { return Vec::new(); }
    class_catalog().into_iter()
        .filter(|e| nation_class_allowed(nation,e.id) && allowed(nation,e.id) && palette_class(lib,nation,e.id) &&
            matches!(e.kind,ClassKind::Unit|ClassKind::Building))
        .filter_map(|e| {
            let mut o=super::preview_object(lib,e.id,nation, &allowed).ok()?;
            prepare_geometry(&mut o,0);
            if !lib.attributes.lists(&o) || from_runtime(&o).is_err() ||
                (!has_geometry(o.class) && lib.final_image(&o).is_none()) { return None; }
            Some((e.id,lib.class_label(&o)))
        }).collect()
}
/// Use live game attributes and a fresh engine ID, not cloned peasant HP.
/// Placement/terrain and native record validation are caller duties.
pub fn create_candidate(lib:&ObjectLibrary,mission:&MissionWorld,owner:u8,
    class_id:usize,cell:[u16;2],allowed:impl Fn(u8,usize)->bool) -> EditResult<(MapObject,Record)> {
    create_oriented(lib,mission,owner,class_id,cell,0,allowed)
}
pub fn create_oriented(lib:&ObjectLibrary,mission:&MissionWorld,owner:u8,
    class_id:usize,cell:[u16;2],orientation:u8,allowed:impl Fn(u8,usize)->bool) -> EditResult<(MapObject,Record)> {
    if !(1..=8).contains(&owner){return Err("unsupported owner");}
    let nation=mission.kingdoms.get(owner as usize-1).ok_or("missing kingdom")?.civilization;
    create_oriented_for_nation(lib,mission,owner,nation,class_id,cell,orientation,allowed)
}
/// Original editor chooses the object's civilization from its catalogue
/// branch, independently of the selected kingdom/player color.
pub fn create_oriented_for_nation(lib:&ObjectLibrary,mission:&MissionWorld,owner:u8,nation:u8,
    class_id:usize,cell:[u16;2],orientation:u8,allowed:impl Fn(u8,usize)->bool) -> EditResult<(MapObject,Record)> {
    if mission.simulation.is_some() || !(1..=8).contains(&owner) ||
        !supported_layout(class_id) { return Err("unsupported placement"); }
    let kingdom=mission.kingdoms.get(owner as usize-1).ok_or("missing kingdom")?;
    if !kingdom.active || !selectable_nations().contains(&nation) ||
        !nation_class_allowed(nation,class_id) || !allowed(nation,class_id) || !lib.objects.contains_key(world::CLASSES[class_id]){
        return Err("class or nation unavailable");
    }
    let mut ids:BTreeSet<_>=mission.objects.iter().map(|o|o.id).collect();
    let first=ids.iter().copied().filter(|&id|id<0xfc17).max().unwrap_or(0).saturating_add(1);
    let mut o=world::starting::new_object(&mut ids,first,class_id,owner,nation,cell,lib)
        .map_err(|_|"game constructor rejected placement")?;
    // The catalog can return default statistics for an absent class.
    // Refuse to turn those defaults into a native map template.
    prepare_geometry(&mut o,orientation);
    if !lib.attributes.lists(&o) || (!has_geometry(o.class) && lib.final_image(&o).is_none()){
        return Err("missing class attributes or image definition");
    }
    let mut r=from_runtime(&o)?;
    // Newly placed map objects inherit HP, maximum HP, attack, defence and mana
    // at scenario start. Retain constructor values for the editor preview.
    o.flags |= super::super::wmp_compat::DEFAULT_STATS;
    o.data[4..8].copy_from_slice(&o.flags.to_le_bytes());
    o.data[26] = 255; // native "use current sight" sentinel
    r.payload.clone_from(&o.data);
    if o.civilization!=nation || r.payload[13]!=nation || o.owner!=owner {return Err("object nation/owner mismatch");}
    if matches!(o.class,class::GATE_STONE|class::GATE_WOOD) {world::automatic_gate(&mut o);}
    Ok((o,r))
}
pub const NEUTRAL_CLASSES:&[(usize,&str)]=&[
    (class::RES_GOLD,"Zloto"),(class::RES_STONE,"Kamien"),(class::FISHPATCH,"Ryby"),
    (class::COW,"Krowa"),(26,"Niedzwiedz"),(class::BIRD,"Ptak"),(class::EAGLE,"Orzel"),
];
/// Neutral deposits use the exact amount layout used by random_map::amount.
pub fn create_neutral(lib:&ObjectLibrary,mission:&MissionWorld,class_id:usize,
    cell:[u16;2],amount:u32)->EditResult<(MapObject,Record)>{
    if !NEUTRAL_CLASSES.iter().any(|&(c,_)|c==class_id){return Err("Nieznany obiekt neutralny");}
    if mission.simulation.is_some(){return Err("Misja jest uruchomiona");}
    let mut ids:BTreeSet<_>=mission.objects.iter().map(|o|o.id).collect();
    let first=ids.iter().copied().filter(|&id|id<0xfc17).max().unwrap_or(0).saturating_add(1);
    let deposit=matches!(class_id,class::RES_GOLD|class::RES_STONE|class::FISHPATCH);
    let mut o=world::starting::new_object(&mut ids,first,class_id,if deposit{0}else{10},0,cell,lib)
        .map_err(|_|"Konstruktor odrzucil obiekt")?;
    if deposit{
        if amount==0||amount>1_000_000{return Err("Nieprawidlowa ilosc surowca");}
        let (at,len)=if class_id==class::FISHPATCH{(56,60)}else{(58,64)};
        o.data.resize(len,0);o.data[at..at+4].copy_from_slice(&amount.to_le_bytes());
        o.data[..2].copy_from_slice(&(len as u16).to_le_bytes());
    }else if o.health==0{return Err("Brak statystyk zwierzecia");}
    if lib.final_image(&o).is_none()&&class_id!=class::FISHPATCH{return Err("Brak grafiki neutralnej");}
    let r=Record{marker:0,code:code(class_id)?,payload:o.data.clone()};
    r.validate()?;Ok((o,r))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_slavic_palette_excludes_foreign_units(){
        let id=|name:&str|world::CLASSES.iter().position(|&n|n==name).unwrap();
        for n in ["carpet","jinn","samurai","ninja","crusader","dragon","troll","mosque","shaolinn","xebec","skeleton"]{
            assert!(!slavic_catalog_class(id(n)),"foreign {n}");
        }
        for n in ["peon","mage","priest","tribal","slinger","shieldman","rider","lancer","retainer","heavyhorse","javelin","watcher","leszy","hen","castle","barrack","magicworkshop","wall_wood","gate_stone"]{
            assert!(slavic_catalog_class(id(n)),"missing {n}");
        }
    }
    #[test]
    fn editor_classic_worker_nation_identity(){
        for nation in [1u8,2,3,4]{
            let mut p=vec![0;56];
            for (at,value) in [(0,56u16),(2,class::PEON as u16),(8,7),(10,9),(14,3),(18,100),(20,100)]{
                p[at..at+2].copy_from_slice(&value.to_le_bytes());
            }
            p[12]=2;p[13]=nation;
            let o=MapObject{class:class::PEON,id:3,x:7,y:9,owner:2,civilization:nation,health:100,max_health:100,data:p,..Default::default()};
            let r=from_runtime(&o).unwrap();
            assert_eq!(r.class().unwrap(),class::PEON);
            assert_eq!(r.payload[12],2);
            assert_eq!(r.payload[13],nation);
        }
    }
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

/// Native ground-object record as used by the map generator.
pub fn create_scenery(lib:&ObjectLibrary,mission:&MissionWorld,index:usize,cell:[u16;2])
    -> EditResult<(MapObject,Record)> {
    let entry=world::mod_objects::active().objects.get(index).ok_or("Brak obiektu moda")?;
    let mut ids=mission.objects.iter().map(|o|o.id).collect();
    let mut object=world::starting::new_object(&mut ids,1,class::GROUND_OBJECT,0,0,cell,lib)
        .map_err(|_|"Nie można utworzyć obiektu terenu")?;
    object.custom_image=entry.key.clone();
    object.data.resize(116,0);
    object.data[..2].copy_from_slice(&116u16.to_le_bytes());
    object.data[56..56+entry.key.len()].copy_from_slice(entry.key.as_bytes());
    object.data[0x5e..0x60].copy_from_slice(&100u16.to_le_bytes());
    object.data[0x64]=1;
    object.data[0x66..0x68].copy_from_slice(&(cell[0]*32).to_le_bytes());
    object.data[0x68..0x6a].copy_from_slice(&(cell[1]*32).to_le_bytes());
    let record=Record{marker:0,code:code(object.class)?,payload:object.data.clone()};
    record.validate()?;
    Ok((object,record))
}
