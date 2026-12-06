//! Combined native editing document. All changes are proposals, validated by
//! the production WMP reader before the UI renders and commits them.
//! History holds compact WMP snapshots, not copies of GPU assets.
use super::{hpfs, records, save, templates};
use crate::{hpfs::Container, map::MapGrid, world::{self, class, MissionWorld, MapObject, ObjectLibrary}};
use std::{collections::BTreeMap, io, path::Path};
use super::triggers::DiplomaticRelation;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct InitialDiplomacy{pub from:u8,pub to:u8,pub relation:DiplomaticRelation,pub sharing:u32,pub mutual:bool,pub shared_victory:bool}

const HISTORY_COUNT: usize = 64;
const HISTORY_BYTES: usize = 64*1024*1024;
type EditResult<T> = Result<T, &'static str>;

pub struct State {
    pub(super) bytes: Vec<u8>,
    pub grid: MapGrid,
    pub mission: MissionWorld,
    pub biome: String,
}
fn decode(bytes: Vec<u8>) -> crate::Result<State> {
    let c=Container::from_bytes(bytes.clone())?;
    let mut headers=c.entries.iter().filter(|e|e.name.to_ascii_lowercase().ends_with(".header"));
    let h=headers.next().ok_or("Brak naglowka WMP")?.name.clone();
    if headers.next().is_some(){return Err("Tylko pojedyncze mapy WMP".into());}
    let grid=MapGrid::read(&c,&h)?;
    let biome=crate::terrain::biome_of(&c.get(&h)?)?;
    let mission=MissionWorld::read_original(&c,&grid)?;
    super::scene::SceneSession::open(&bytes,mission.clone(),&grid)?;
    Ok(State{bytes,grid,mission,biome})
}
fn key(grid:&MapGrid,suffix:&str)->Vec<u8>{
    format!("{}.{suffix}",grid.name).replace('\\',"/").to_ascii_lowercase().chars().map(|c|c as u8).collect()
}
fn data<'a>(a:&'a hpfs::Archive,k:&[u8])->EditResult<&'a [u8]>{
    a.files.get(k).map(|m|m.data.as_slice()).ok_or("Brak wymaganego elementu WMP")
}
/// Only known, unique live object-description records with a zero unknown
/// tail are accepted by general object tools. Existing opaque data remains
/// readable, but does not permit deletion or copying.
fn known_identity_ids(s:&State,a:&hpfs::Archive)->EditResult<std::collections::BTreeSet<u16>>{
    let mut ids=std::collections::BTreeSet::new();
    if let Some(ext)=a.files.get(&key(&s.grid,"objext")){
        if ext.data.len()%258!=0{return Err("Nieprawidłowe rozszerzenia obiektów");}
        for p in ext.data.chunks_exact(258){
            let id=u16::from_le_bytes([p[0],p[1]]);
            if !ids.insert(id)||object_pos(s,id).is_err()||p[194..].iter().any(|&v|v!=0){
                return Err("Nieznane lub niejednoznaczne rozszerzenie obiektu");
            }
        }
    }
    Ok(ids)
}
fn no_scripts(s:&State,a:&hpfs::Archive)->EditResult<()> {
    known_identity_ids(s,a)?;
    let h=data(a,&key(&s.grid,"header"))?;
    if crate::script::counts(h)[..3].iter().any(|&v|v!=0) ||
        ["events","actions","rules","sounds"].iter().any(|suffix|
            a.files.get(&key(&s.grid,suffix)).is_some_and(|m|!m.data.is_empty())) ||
        s.mission.campaign || s.mission.conversation_error.is_some() ||
        !s.mission.conversations.is_empty() || !s.mission.sounds.is_empty(){
        return Err("Edycja map ze skryptami, opisami obiektow lub dzwiekami zablokowana");
    }
    Ok(())
}
/// Clipboard insertion does not delete or renumber existing records. Only
/// independently verified editor-owned rules may coexist with this operation.
fn clipboard_script_ids(s:&State,a:&hpfs::Archive)->crate::Result<std::collections::BTreeSet<u16>>{
    let identities=known_identity_ids(s,a)?;
    if ["sounds"].iter().any(|suffix|a.files.get(&key(&s.grid,suffix)).is_some_and(|m|!m.data.is_empty()))||
        s.mission.conversation_error.is_some()||!s.mission.conversations.is_empty()||!s.mission.sounds.is_empty(){
        return Err("Wklejanie z nieznanymi odwołaniami obiektów, dialogami lub dźwiękami jest zablokowane".into());
    }
    let h=data(a,&key(&s.grid,"header"))?;
    let member=|suffix:&str|a.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
    let mut ids=super::triggers::clipboard_reserved_ids(h,member("events"),member("actions"),member("rules"))?;
    ids.extend(identities);
    let parsed=crate::script::Script::parse(crate::script::counts(h),member("events"),member("actions"),member("rules"))?;
    if parsed!=s.mission.script{return Err("Skrypt różni się od odczytu silnika".into());}
    Ok(ids)
}
fn safe_remove(r:&records::Record)->bool{
    let Ok(c)=r.class() else{return false};
    let p=&r.payload;
    // Unknown reference-bearing tails must never be silently discarded or
    // left dangling. Constructor-backed common records and geometry only.
    let resource=matches!(c,class::RES_GOLD|class::RES_STONE|class::FISHPATCH);
    if resource {
        return p[4..8]==[0;4] && p[28..56].iter().all(|&b|b==0) &&
            (if c==class::FISHPATCH{p.len()==60}else{p.len()==64});
    }
    if p.len()!=56 && !(p.len()==64 &&
        matches!(c,class::WALL_STONE|class::WALL_WOOD|class::GATE_STONE|class::GATE_WOOD|class::BRIDGE)){return false;}
    u32::from_le_bytes(p[4..8].try_into().unwrap()) & !world::wmp_compat::DEFAULT_STATS == 0
        && p[28..56].iter().all(|&b|b==0) &&
        (p.len()==56 || p[58..].iter().all(|&b|b==0))
}
pub const MAX_CLIPBOARD_ITEMS:usize=4096;
#[derive(Clone)]
pub struct Clipboard{
    pub anchor:[u16;2],
    pub objects:Vec<MapObject>,
    records:Vec<records::Record>,
    pub trees:Vec<([u16;2],u8)>,
    inventory:Vec<[u16;2]>,
}
impl Clipboard{
    pub fn len(&self)->usize{self.objects.len()+self.trees.len()}
    pub fn is_empty(&self)->bool{self.len()==0}
}
/// A plain native record has no cross-object reference fields. Preserve all
/// documented stat fields, including explicitly configured mana, verbatim.
fn copy_record_safe(r:&records::Record,o:&MapObject)->bool{
    if r.validate().is_err()||r.id().ok()!=Some(o.id)||r.class().ok()!=Some(o.class)||
        o.mole!=0||o.control!=[0;8]||o.sight!=[0;8]{return false;}
    let p=&r.payload;
    // The WMP reader adds runtime-only automatic gate bytes. Do not copy
    // them into the native record, but verify that the reader transformation
    // is exactly the one expected before allowing the original 64-byte gate.
    if matches!(o.class,class::GATE_STONE|class::GATE_WOOD){
        let mut decoded=o.clone();decoded.data=p.clone();world::automatic_gate(&mut decoded);
        if decoded.data!=o.data{return false;}
    }else if p!=&o.data{return false;}
    // Ground items produced by the native item constructor: independent
    // image, modifiers, spell and charges. Scrolls/soul gems with external
    // references are not accepted as ordinary portable items.
    let item_size=match o.class{class::ITEM_PLUSPLUS|class::ITEM_HEALTH=>0x6a,class::ITEM_MAGIC=>0x70,_=>0};
    if item_size!=0&&p.len()==item_size&&o.selectable()&&o.owner==0&&o.flags==0&&!o.custom_image.is_empty(){
        return p[40..56].iter().all(|&b|b==0)&&p[0..2]==(item_size as u16).to_le_bytes();
    }
    // Registered terrain scenery has a known 116-byte constructor layout.
    if o.class==class::GROUND_OBJECT&&p.len()==116&&o.flags==0&&o.owner==0&&
        world::mod_objects::active().objects.iter().any(|e|e.key==o.custom_image){
        return p[0..2]==116u16.to_le_bytes()&&p[102..104]==(o.x*32).to_le_bytes()&&p[104..106]==(o.y*32).to_le_bytes();
    }
    if safe_remove(r){return o.selectable()&&o.custom_image.is_empty();}
    if o.selectable()&&o.custom_image.is_empty()&&p.len()==56&&templates::supported_layout(o.class){
        return u32::from_le_bytes(p[4..8].try_into().unwrap())&!world::wmp_compat::DEFAULT_STATS==0&&
            p[30..36].iter().chain(&p[40..56]).all(|&b|b==0);
    }
    false
}
fn shifted_cell(cell:[u16;2],anchor:[u16;2],to:[u16;2],side:usize)->EditResult<[u16;2]>{
    let x=i32::from(cell[0])-i32::from(anchor[0])+i32::from(to[0]);
    let y=i32::from(cell[1])-i32::from(anchor[1])+i32::from(to[1]);
    if x<0||y<0||x as usize>=side||y as usize>=side{return Err("Kopia wychodzi poza mapę");}
    Ok([x as u16,y as u16])
}
fn object_pos(s:&State,id:u16)->EditResult<usize>{
    if id==0{return Err("Nie wybrano obiektu");}
    let mut matches=s.mission.objects.iter().enumerate().filter(|(_,o)|o.id==id);
    let (index,_)=matches.next().ok_or("Brak obiektu")?;
    if matches.next().is_some(){return Err("Powtarzające się ID obiektu");}
    Ok(index)
}
fn same_object(a:&MapObject,b:&MapObject)->bool{
    (a.id,a.class,a.owner,a.civilization,a.x,a.y,a.health,a.max_health,a.variant,a.flags)
        ==(b.id,b.class,b.owner,b.civilization,b.x,b.y,b.health,b.max_health,b.variant,b.flags)
        && a.data==b.data && super::hero::same_identity(a,b)
}
#[derive(Clone,Copy,Debug)]
pub enum PlayerEdit{Nation(u8),Active(bool),Color(u8),Team(u8),Computer(bool),Resources([u32;4]),Start([u16;2])}
#[derive(Clone,Copy,Debug)]
pub enum Edit {
    Move{ id:u16, cell:[u16;2] },
    Place{ owner:u8, nation:u8, class_id:usize, cell:[u16;2], orientation:u8 },
    Scenery{index:usize,cell:[u16;2]},
    Neutral{class_id:usize,cell:[u16;2],amount:u32},
    Delete{ id:u16 },
    Duplicate{ id:u16, cell:[u16;2] },
    Paint{ cell:[u16;2], kind:u8, radius:u8 },
    Tree{ cell:[u16;2], image:u8 },
    Forest{ cell:[u16;2], image:u8, radius:u8 },
    Cliff{cell:[u16;2],frame:Option<u8>},
    Player{ owner:u8, change:PlayerEdit },
    Blank,
}
/// Zero denotes inherited class stats for word fields; 255 for sight.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ObjectStats{
    pub hp:u16,pub max_hp:u16,pub attack:u16,pub defense:u16,pub sight:u8,pub mana:u16,pub max_mana:u16,
}
impl ObjectStats{
    fn read(p:&[u8])->Self{
        let flags=u32::from_le_bytes(p[4..8].try_into().unwrap());
        let word=|at:usize,flag:u32|if flags&flag!=0{0}else{u16::from_le_bytes([p[at],p[at+1]])};
        Self{hp:word(18,0x40),max_hp:word(20,0x80),attack:word(22,0x100),defense:word(24,0x200),
            sight:p[26],mana:word(36,0x800),max_mana:word(38,0x800)}
    }
    fn patch(self,p:&mut [u8])->EditResult<()>{
        if self.hp>0&&self.max_hp>0&&self.hp>self.max_hp{return Err("HP przekracza maksymalne HP");}
        if self.mana>0&&self.max_mana>0&&self.mana>self.max_mana{return Err("Mana przekracza maksymalną manę");}
        let old=Self::read(p);
        let mut flags=u32::from_le_bytes(p[4..8].try_into().unwrap());
        for (at,flag,before,after) in [(18,0x40,old.hp,self.hp),(20,0x80,old.max_hp,self.max_hp),
            (22,0x100,old.attack,self.attack),(24,0x200,old.defense,self.defense)]{
            if before!=after{
                if after==0{flags|=flag;}else{flags&=!flag;}
                put_word(p,at,after);
            }
        }
        // Both mana words share one native inheritance flag. Do not silently
        // change its meaning merely because the dialog was opened.
        if (old.mana,old.max_mana)!=(self.mana,self.max_mana){
            if self.mana==0&&self.max_mana==0{flags|=0x800;}
            else if self.mana==0||self.max_mana==0{return Err("Ustaw obie wartości many lub obie jako domyślne (0)");}
            else{flags&=!0x800;}
            put_word(p,36,self.mana);put_word(p,38,self.max_mana);
        }
        if old.sight!=self.sight{p[26]=self.sight;}
        p[4..8].copy_from_slice(&flags.to_le_bytes());Ok(())
    }
}
/// Only fields whose exact original header representation is known.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ScenarioSettings {
    pub no_fog:bool,pub explored:bool,pub population:u16,
}
impl ScenarioSettings {
    fn read(h:&[u8])->EditResult<Self>{
        if h.len()<0x132{return Err("Niepełny nagłówek scenariusza");}
        Ok(Self{no_fog:h[0x4e]!=0,explored:h[0x4f]!=0,
            population:u16::from_le_bytes([h[0x128],h[0x129]])})
    }
    fn patch(self,h:&mut [u8])->EditResult<()>{
        let old=Self::read(h)?;
        if self.population==0&&old.population!=0{return Err("Limit populacji musi być większy od zera");}
        // Preserve even noncanonical legacy boolean representations if unchanged.
        if self.no_fog!=old.no_fog{h[0x4e]=u8::from(self.no_fog);}
        if self.explored!=old.explored{h[0x4f]=u8::from(self.explored);}
        if self.population!=old.population{put_word(h,0x128,self.population);}
        Ok(())
    }
}
pub struct Proposal{ pub state:State, pub selected:Option<u16> }
pub struct Workspace{
    original:Vec<u8>,
    pub state:State,
    undo:Vec<Vec<u8>>,
    redo:Vec<Vec<u8>>,
}
fn put_word(p:&mut [u8],offset:usize,v:u16){p[offset..offset+2].copy_from_slice(&v.to_le_bytes());}
fn put_cell(p:&mut [u8],cell:[u16;2]){put_word(p,8,cell[0]);put_word(p,10,cell[1]);}

impl Workspace{
    pub fn open(raw:Vec<u8>)->crate::Result<Self>{
        let state=decode(raw.clone())?;
        Ok(Self{original:raw,state,undo:Vec::new(),redo:Vec::new()})
    }
    pub fn mission(&self)->MissionWorld{self.state.mission.clone()}
    pub fn can_undo(&self)->bool{!self.undo.is_empty()}
    pub fn can_redo(&self)->bool{!self.redo.is_empty()}
    pub fn undo_preview(&self)->crate::Result<Option<State>>{self.undo.last().cloned().map(decode).transpose()}
    pub fn redo_preview(&self)->crate::Result<Option<State>>{self.redo.last().cloned().map(decode).transpose()}
    fn push(stack:&mut Vec<Vec<u8>>,value:Vec<u8>){
        if value.len()>HISTORY_BYTES{stack.clear();return;}
        stack.push(value);
        let mut bytes=stack.iter().map(Vec::len).sum::<usize>();
        while stack.len()>HISTORY_COUNT || bytes>HISTORY_BYTES {bytes-=stack.remove(0).len();}
    }
    /// The caller renders the proposed State successfully before commit.
    pub fn commit(&mut self,next:State){
        if next.bytes==self.state.bytes{return;}
        let old=std::mem::replace(&mut self.state,next);
        Self::push(&mut self.undo,old.bytes);
        self.redo.clear();
    }
    pub fn commit_undo(&mut self,next:State){
        if self.undo.last()!=Some(&next.bytes){return;}
        self.undo.pop();
        let old=std::mem::replace(&mut self.state,next);
        Self::push(&mut self.redo,old.bytes);
    }
    pub fn commit_redo(&mut self,next:State){
        if self.redo.last()!=Some(&next.bytes){return;}
        self.redo.pop();
        let old=std::mem::replace(&mut self.state,next);
        Self::push(&mut self.undo,old.bytes);
    }
    /// Rebuild once from the original archive to avoid accumulating dead
    /// allocation pages on each insertion/deletion. All unrelated members
    /// remain byte-identical.
    fn rewrite(&self,a:&hpfs::Archive,changes:BTreeMap<Vec<u8>,Vec<u8>>)->crate::Result<State>{
        let original=hpfs::read(&self.original)?;
        let mut replacements=BTreeMap::new();
        let hn=key(&self.state.grid,"header");
        let scripts=["events","actions","rules","forbidden.buildings","forbidden.units","forbidden.researches","forbidden.upgrades","initial.researches","objext","conv","otinventory"].map(|s|key(&self.state.grid,s));
        let allowed=["objects","header","tiles","kingdominfo","diplomacy","events","actions","rules","forbidden.buildings","forbidden.units","forbidden.researches","forbidden.upgrades","initial.researches","objext","conv","otinventory"].map(|s|key(&self.state.grid,s));
        if original.files.keys().any(|k|!a.files.contains_key(k))||
            a.files.keys().any(|k|!original.files.contains_key(k)&&!scripts.contains(k)&&!hpfs::editor_asset_member(k))||
            changes.keys().any(|k|!allowed.contains(k)){
            return Err("Zmieniono katalog WMP poza obsługiwanymi rekordami".into());
        }
        let mut additions=BTreeMap::new();
        for (k,m) in &original.files{
            let value=changes.get(k).or_else(||a.files.get(k).map(|v|&v.data)).ok_or("Brak członu")?;
            if value!=&m.data{
                if !allowed.contains(k){return Err("Zmieniono dane poza edytorem".into());}
                replacements.insert(k.clone(),value.clone());
            }
        }
        for k in scripts{
            if !original.files.contains_key(&k){
                if let Some(value)=changes.get(&k).or_else(||a.files.get(&k).map(|m|&m.data)){
                    additions.insert(k,value.clone());
                }
            }
        }
        let bytes=hpfs::rewrite(&self.original,&replacements)?;
        let mut bytes=hpfs::add_script_members(&bytes,&hn,&additions)?;
        // Preserve previously imported portrait assets across later edits.
        for (k,m) in &a.files{
            if !original.files.contains_key(k)&&hpfs::editor_asset_member(k){
                bytes=hpfs::set_root_member(&bytes,std::str::from_utf8(k)?,m.data.clone())?;
            }
        }
        decode(bytes)
    }
    /// Cursor preview uses the same constructor and placement test as the
    /// eventual transaction, without writing or decoding another archive.
    pub fn placement_preview(&self,op:Edit,lib:&ObjectLibrary)->([usize;2],bool){
        let s=&self.state;
        let object=match op{
            Edit::Place{owner,nation,class_id,cell,orientation}=>templates::create_oriented_for_nation(
                lib,&s.mission,owner,nation,class_id,cell,orientation,templates::nation_class_allowed),
            Edit::Scenery{index,cell}=>templates::create_scenery(lib,&s.mission,index,cell),
            Edit::Neutral{class_id,cell,amount}=>templates::create_neutral(lib,&s.mission,class_id,cell,amount),
            _=>return ([1,1],false),
        };
        let Ok((o,_))=object else{return ([1,1],false);};
        let cell=[o.x,o.y];
        let size=if o.class==class::FISHPATCH{[2,2]}
            else if class::is_unit(o.class){world::unit_cells(o.class)}else{lib.cell_footprint(&o)};
        let mut mission=s.mission.clone();
        let i=mission.objects.len();mission.objects.push(o);
        (size,crate::gameplay::editor_can_move(&s.grid,&mission,lib,i,cell))
    }
    pub fn propose(&self,op:Edit,lib:&ObjectLibrary)->crate::Result<Proposal>{
        let s=&self.state;
        let a=hpfs::read(&s.bytes)?;
        no_scripts(s,&a)?;
        let identity_ids=known_identity_ids(s,&a)?;
        if matches!(op,Edit::Blank)&&!s.mission.initial_inventory.is_empty(){return Err("Najpierw usuń przypisania wyposażenia".into());}
        if let Edit::Delete{id}|Edit::Duplicate{id,..}=op{
            if s.mission.initial_inventory.iter().any(|pair|pair.contains(&id)){return Err("Najpierw usuń przypisanie wyposażenia lub użyj schowka".into());}
        }
        if matches!(op,Edit::Blank)&&!identity_ids.is_empty(){return Err("Najpierw usuń opisy obiektów".into());}
        if let Edit::Delete{id}|Edit::Duplicate{id,..}=op{
            if identity_ids.contains(&id){return Err("Użyj schowka dla nazwanego obiektu; usuwanie rozszerzeń wymaga osobnej operacji".into());}
        }
        let on=key(&s.grid,"objects");let hn=key(&s.grid,"header");
        let kn=key(&s.grid,"kingdominfo");let tn=key(&s.grid,"tiles");
        let header=data(&a,&hn)?;
        let mut recs=records::decode(data(&a,&on)?,header)?;
        let mut expected=s.mission.clone();
        let mut grid=s.grid.clone();
        let mut changes=BTreeMap::new();
        let mut objects_changed=false;
        let mut selected=None;
        let mut king_expected=None;
        match op{
            Edit::Move{id,cell}=>{
                let i=object_pos(s,id)?;
                let o=&s.mission.objects[i];
                if !o.selectable() || o.flags & !world::wmp_compat::DEFAULT_STATS != 0 ||
                    !crate::gameplay::editor_can_move(&s.grid,&s.mission,lib,i,cell){
                    return Err("Nieprawidlowe miejsce lub obiekt".into());
                }
                let r=recs.get_mut(i).ok_or("Obiekt nie jest rekordem WMP")?;
                put_cell(&mut r.payload,cell);
                let o=&mut expected.objects[i];o.x=cell[0];o.y=cell[1];put_cell(&mut o.data,cell);
                selected=Some(id);objects_changed=true;
            }
            Edit::Place{owner,nation,class_id,cell,orientation}=>{
                let (o,r)=templates::create_oriented_for_nation(lib,&s.mission,owner,nation,class_id,cell,orientation,templates::nation_class_allowed)?;
                selected=Some(o.id);
                let i=expected.objects.len();
                expected.objects.push(o);
                if !crate::gameplay::editor_can_move(&s.grid,&expected,lib,i,cell){return Err("Pole zajete lub zly teren".into());}
                recs.push(r);objects_changed=true;
            }
            Edit::Neutral{cell,..}|Edit::Scenery{cell,..}=>{
                let (o,r)=match op{
                    Edit::Scenery{index,..}=>templates::create_scenery(lib,&s.mission,index,cell)?,
                    Edit::Neutral{class_id,amount,..}=>templates::create_neutral(lib,&s.mission,class_id,cell,amount)?,
                    _=>unreachable!(),
                };
                selected=Some(o.id);
                let i=expected.objects.len();expected.objects.push(o);
                if !crate::gameplay::editor_can_move(&s.grid,&expected,lib,i,cell){return Err("Pole zajete lub zly teren".into());}
                recs.push(r);objects_changed=true;
            }
            Edit::Delete{id}=>{
                let i=object_pos(s,id)?;
                if recs.iter().any(|r|!safe_remove(r)) || i>=recs.len() {
                    return Err("Usuwanie zablokowane: nieznane odwolania obiektow".into());
                }
                recs.remove(i);expected.objects.remove(i);objects_changed=true;
            }
            Edit::Duplicate{id,cell}=>{
                let i=object_pos(s,id)?;
                let o=s.mission.objects.get(i).ok_or("Brak obiektu")?;
                let mut r=recs.get(i).ok_or("Brak rekordu")?.clone();
                if !safe_remove(&r)||!o.selectable(){return Err("Nieznany format kopiowanego obiektu".into());}
                let used:std::collections::BTreeSet<_>=s.mission.objects.iter().map(|o|o.id).collect();
                let first=used.iter().copied().filter(|&v|v<0xfc17).max().unwrap_or(0).saturating_add(1);
                let id=(first..0xfc17).chain(1..first.min(0xfc17)).find(|v|!used.contains(v)).ok_or("Brak ID")?;
                let mut o=o.clone();o.id=id;o.x=cell[0];o.y=cell[1];
                put_word(&mut r.payload,14,id);put_cell(&mut r.payload,cell);
                put_word(&mut o.data,14,id);put_cell(&mut o.data,cell);
                let i=expected.objects.len();expected.objects.push(o);
                if !crate::gameplay::editor_can_move(&s.grid,&expected,lib,i,cell){return Err("Pole zajete lub zly teren".into());}
                recs.push(r);selected=Some(id);objects_changed=true;
            }
            Edit::Paint{cell,kind,radius}=>{
                let changed=super::paint::surface(&mut grid,cell,kind,radius)?;
                free_terrain(s,lib,&changed)?;
            }
            Edit::Tree{cell,image}=>{
                let changed=super::paint::tree(&mut grid,cell,image)?;
                free_terrain(s,lib,&changed)?;
            }
            Edit::Forest{cell,image,radius}=>{
                let changed=super::paint::forest(&mut grid,cell,image,radius)?;
                free_terrain(s,lib,&changed)?;
            }
            Edit::Cliff{cell,frame}=>{
                let changed=super::paint::cliff(&mut grid,cell,frame)?;
                free_terrain(s,lib,&changed)?;
            }
            Edit::Player{owner,change}=>{
                if !(1..=8).contains(&owner){return Err("Nieprawidlowy gracz".into());}
                let mut bytes=data(&a,&kn)?.to_vec();
                if bytes.len()!=8*152{return Err("Nieprawidlowe dane graczy".into());}
                let p=&mut bytes[(owner as usize-1)*152..owner as usize*152];
                let owns=s.mission.objects.iter().any(|o|o.owner==owner);
                match change{
                    PlayerEdit::Nation(n)=>{
                        if !super::selectable_nations().contains(&n){return Err("Nacja niedostepna".into());}
                        if owns&&p[88]!=n{return Err("Najpierw usun obiekty tego gracza".into());}
                        p[88]=n;
                    }
                    PlayerEdit::Active(v)=>{
                        if owns&&!v{return Err("Gracz ma obiekty".into());}
                        p[64]=u8::from(v);
                    }
                    PlayerEdit::Color(v)=>{if !(1..=8).contains(&v){return Err("Nieprawidlowy kolor".into());}p[66]=v;}
                    PlayerEdit::Team(v)=>{if v>4{return Err("Nieprawidlowa druzyna".into());}p[67]=v;}
                    PlayerEdit::Computer(v)=>{p[122]=u8::from(v);p[121]=if v{3}else{0};}
                    PlayerEdit::Resources(v)=>{for (i,n) in v.iter().enumerate(){p[68+4*i..72+4*i].copy_from_slice(&n.to_le_bytes());}}
                    PlayerEdit::Start(cell)=>{
                        if cell.iter().any(|&v|v==0||v as usize>=s.grid.side){return Err("Punkt startowy poza mapa".into());}
                        put_word(p,84,cell[0]);put_word(p,86,cell[1]);
                    }
                }
                if matches!(change,PlayerEdit::Active(_)){
                    let n=bytes.chunks_exact(152).filter(|p|p[64]!=0).count()as u8;
                    if n==0{return Err("Musi pozostac aktywny gracz".into());}
                    let mut h=header.to_vec();h[0x4c]=n;h[0x4d]=n;
                    changes.insert(hn.clone(),h);
                }
                king_expected=Some(bytes.clone());changes.insert(kn.clone(),bytes);
            }
            Edit::Blank=>{
                // Same dimensions/terrain/players as the source; no new
                // unverified header layout and no destructive disk overwrite.
                recs.clear();expected.objects.clear();objects_changed=true;
            }
        }
        if objects_changed{
            // The game itself computes wall adjacency, not the editor.
            let is_geometry=|o:&MapObject|matches!(o.class,class::WALL_STONE|class::WALL_WOOD|class::GATE_STONE|class::GATE_WOOD);
            let before_geometry=s.mission.objects.iter().filter(|o|is_geometry(o)).map(|o|(o.id,o.x,o.y,o.class,o.byte(56))).collect::<Vec<_>>();
            let after_geometry=expected.objects.iter().filter(|o|is_geometry(o)).map(|o|(o.id,o.x,o.y,o.class,o.byte(56))).collect::<Vec<_>>();
            if before_geometry!=after_geometry{
                let mut old=s.mission.clone();old.refresh_walls(lib,s.grid.side);
                let mut refreshed=expected.clone();refreshed.refresh_walls(lib,s.grid.side);
                for ((r,o),new) in recs.iter_mut().zip(&mut expected.objects).zip(&refreshed.objects){
                    if !matches!(o.class,class::WALL_STONE|class::WALL_WOOD){continue;}
                    let unchanged=old.objects.iter().find(|p|p.id==o.id)
                        .is_some_and(|p|p.word(56)==new.word(56)&&p.x==o.x&&p.y==o.y);
                    if unchanged{continue;}
                    if r.payload.len()<58 || new.data.len()<58{return Err("Niepelny rekord muru".into());}
                    r.payload[16..18].copy_from_slice(&new.data[16..18]);
                    r.payload[56..58].copy_from_slice(&new.data[56..58]);
                    *o=new.clone();
                }
            }
            let (o,h)=records::encode(&recs,header)?;
            changes.insert(on,o);changes.insert(hn,h);
        }
        if grid.cells!=s.grid.cells{
            changes.insert(tn,grid.cells.iter().flat_map(|v|v.to_le_bytes()).collect());
        }
        let next=self.rewrite(&a,changes)?;
        if next.grid.side!=grid.side||next.grid.cells!=grid.cells||next.biome!=s.biome||
            next.mission.objects.len()!=expected.objects.len() ||
            next.mission.objects.iter().zip(&expected.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Kontrola przez silnik wykryla roznice".into());
        }
        if let Some(k)=king_expected{
            let check=hpfs::read(&next.bytes)?;
            if data(&check,&kn)?!=k.as_slice(){return Err("Dane graczy nie zgadzaja sie".into());}
        }
        Ok(Proposal{state:next,selected})
    }
    pub fn ai_settings(&self,player:u8)->crate::Result<super::ai_settings::Settings>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        super::ai_settings::read(data(&archive,&key(&s.grid,"kingdominfo"))?,&s.mission,player)
    }
    pub fn propose_ai(&self,player:u8,value:&super::ai_settings::Settings)->crate::Result<State>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let kn=key(&s.grid,"kingdominfo");
        let before=data(&archive,&kn)?;
        let bytes=super::ai_settings::patch(before,&s.mission,player,value)?;
        if bytes==before{return decode(s.bytes.clone());}
        let next=self.rewrite(&archive,BTreeMap::from([(kn.clone(),bytes.clone())]))?;
        let checked=hpfs::read(&next.bytes)?;
        if data(&checked,&kn)?!=bytes.as_slice()||
            super::ai_settings::read(&bytes,&next.mission,player)?!=*value||
            next.mission.script!=s.mission.script||
            !super::technology::same_rules(&next.mission,&s.mission)||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b))||
            archive.files.iter().any(|(k,m)|k!=&kn&&checked.files.get(k).map(|v|&v.data)!=Some(&m.data)){
            return Err("Zmiana AI naruszyła dane mapy".into());
        }
        Ok(next)
    }
    pub fn technology_lists(&self)->crate::Result<super::technology::Lists>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        super::technology::read(&archive,&s.grid,&s.mission)
    }
    pub fn propose_technology(&self,player:u8,lists:&super::technology::Lists)->crate::Result<State>{
        if !(1..=8).contains(&player)||!self.state.mission.kingdoms.get(player as usize-1).is_some_and(|k|k.active){return Err("Wybierz aktywne królestwo".into());}
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let changes=super::technology::changes(&archive,&s.grid,&s.mission,player,lists)?;
        if changes.is_empty(){return decode(s.bytes.clone());}
        let next=self.rewrite(&archive,changes.clone())?;
        let check=hpfs::read(&next.bytes)?;
        if next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.script!=s.mission.script||next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b))||
            archive.files.iter().any(|(k,m)|!changes.contains_key(k)&&check.files.get(k).map(|v|&v.data)!=Some(&m.data))||
            changes.iter().any(|(k,v)|check.files.get(k).map(|m|&m.data)!=Some(v)){
            return Err("Zmiana technologii naruszyła dane mapy".into());
        }
        let actual=super::technology::read(&check,&next.grid,&next.mission)?;
        if &actual!=lists{return Err("Silnik nie potwierdził list technologii".into());}
        Ok(next)
    }
    pub fn initial_diplomacy(&self)->crate::Result<[u32;64]>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let bytes=data(&archive,&key(&s.grid,"diplomacy"))?;
        if bytes.len()!=256{return Err("Nieobsługiwany rozmiar dyplomacji WMP".into());}
        let mut matrix=[0u32;64];
        for (i,b) in bytes.chunks_exact(4).enumerate(){matrix[i]=u32::from_le_bytes(b.try_into().unwrap());}
        if s.mission.diplomacy.as_slice()!=matrix{return Err("Dyplomacja różni się od odczytu silnika".into());}
        Ok(matrix)
    }
    pub fn propose_initial_diplomacy(&self,value:InitialDiplomacy)->crate::Result<State>{
        let s=&self.state;let mut matrix=self.initial_diplomacy()?;
        if value.from==value.to||[value.from,value.to].iter().any(|&p|!(1..=8).contains(&p)||!s.mission.kingdoms.get(p as usize-1).is_some_and(|k|k.active)){
            return Err("Wybierz dwa różne aktywne królestwa".into());
        }
        if value.sharing&!7!=0||value.relation!=DiplomaticRelation::Ally&&value.sharing!=0{return Err("Współdzielenie dostępne tylko dla sojuszu".into());}
        let a=value.from as usize-1;let b=value.to as usize-1;
        let update=|old:u32|old&!(0x7000_0077)|value.relation.attitude()|value.sharing;
        matrix[a*8+b]=update(matrix[a*8+b]);
        if value.mutual{matrix[b*8+a]=update(matrix[b*8+a]);}
        matrix[a*9]=(matrix[a*9]&!8)|if value.shared_victory{8}else{0};
        let archive=hpfs::read(&s.bytes)?;
        let bytes=matrix.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
        let member=key(&s.grid,"diplomacy");
        let next=self.rewrite(&archive,BTreeMap::from([(member.clone(),bytes)]))?;
        let checked=hpfs::read(&next.bytes)?;
        if next.mission.diplomacy.as_slice()!=matrix||archive.files.iter().any(|(k,m)|k!=&member&&checked.files.get(k).map(|v|&v.data)!=Some(&m.data)){
            return Err("Kontrola zapisu dyplomacji nieudana".into());
        }
        Ok(next)
    }
    pub fn scenario_settings(&self)->crate::Result<ScenarioSettings>{
        let a=hpfs::read(&self.state.bytes)?;
        Ok(ScenarioSettings::read(data(&a,&key(&self.state.grid,"header"))?)?)
    }
    /// Header-only edits are independent of script IDs and record offsets.
    /// Keep all existing members, including scripts, byte-identical.
    pub fn propose_scenario_settings(&self,value:ScenarioSettings)->crate::Result<State>{
        let s=&self.state;let a=hpfs::read(&s.bytes)?;
        let hn=key(&s.grid,"header");let mut header=data(&a,&hn)?.to_vec();
        value.patch(&mut header)?;
        let next=self.rewrite(&a,BTreeMap::from([(hn.clone(),header.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if a.files.keys().ne(check.files.keys())||data(&check,&hn)?!=header.as_slice()||
            a.files.iter().any(|(k,m)|k!=&hn&&check.files[k].data!=m.data)||
            next.grid.side!=s.grid.side||next.grid.cells!=s.grid.cells||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Zmiana ustawień naruszyła dane mapy".into());
        }
        let mut rules=s.mission.game_rules.clone();
        rules.no_fog=value.no_fog;rules.explored=value.explored;rules.population=value.population as usize;
        if next.mission.game_rules!=rules{return Err("Silnik nie potwierdził ustawień".into());}
        Ok(next)
    }
    /// Parse through the same interpreter as the game. Do not silently use the
    /// empty fallback script installed by the map loader on a malformed member.
    pub fn propose_story_asset(&self,extension:&str,bytes:Vec<u8>)->crate::Result<State>{
        if bytes.len()>8*1024*1024{return Err("Zasób narracji przekracza 8 MB".into());}
        let ext=extension.to_ascii_lowercase();
        let kind=match ext.as_str(){
            "bmp" if bytes.len()<=1024*1024&&crate::bitmap::Bitmap::decode(&bytes,false).is_ok()=>"bmp",
            "wav" if bytes.len()>=44&&bytes.starts_with(b"RIFF")&&bytes.get(8..12)==Some(b"WAVE")=>"wav",
            "mid"|"midi" if bytes.len()>=14&&bytes.starts_with(b"MThd")=>"mid",
            _=>return Err("Nieobsługiwany lub uszkodzony BMP, WAV albo MIDI".into()),
        };
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let name=(1..=65535).map(|i|format!("userotevent_{i}.{kind}")).find(|n|!archive.files.contains_key(n.as_bytes())).ok_or("Brak wolnej nazwy zasobu")?;
        let next=decode(hpfs::set_root_member(&s.bytes,&name,bytes.clone())?)?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,name.as_bytes())?!=bytes.as_slice()||
            archive.files.iter().any(|(k,m)|check.files.get(k).map(|v|&v.data)!=Some(&m.data))||
            next.mission.script!=s.mission.script||next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Import naruszył dane mapy".into());
        }
        Ok(next)
    }
    pub fn story_assets(&self)->crate::Result<[Vec<String>;3]>{
        let a=hpfs::read(&self.state.bytes)?;
        let mut lists:[Vec<String>;3]=std::array::from_fn(|_|vec![String::new()]);
        for (k,m) in &a.files{
            let Ok(name)=std::str::from_utf8(k)else{continue;};
            if name.len()>127||name.contains(".."){continue;}
            if name.ends_with(".bmp")&&m.data.len()<=1024*1024&&crate::bitmap::Bitmap::decode(&m.data,false).is_ok(){lists[0].push(name.into());}
            if name.ends_with(".wav")&&m.data.starts_with(b"RIFF")&&m.data.get(8..12)==Some(b"WAVE"){lists[1].push(name.into());}
            if (name.ends_with(".mid")||name.ends_with(".midi"))&&m.data.starts_with(b"MThd"){lists[2].push(name.into());}
        }
        Ok(lists)
    }
    pub fn propose_dialogue_edit(&self,name:&str,index:u16,change:&super::conversations::PhraseEdit)->crate::Result<State>{
        use super::conversations::PhraseEdit;
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;let k=key(&s.grid,"conv");
        if s.mission.conversation_error.is_some(){return Err("Nie można zmieniać uszkodzonych rozmów".into());}
        if let PhraseEdit::Speaker(id)=change{
            let o=&s.mission.objects[object_pos(s,*id)?];
            if !o.selectable()||!class::is_unit(o.class){return Err("Rozmówca musi być istniejącą jednostką".into());}
        }
        let bytes=super::conversations::edit(data(&archive,&k)?,name,index,change)?;
        let next=self.rewrite(&archive,BTreeMap::from([(k.clone(),bytes.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&k)?!=bytes.as_slice()||next.mission.conversation_error.is_some()||
            next.mission.conversations.len()!=s.mission.conversations.len()||
            next.mission.script!=s.mission.script||next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b))||
            archive.files.iter().any(|(n,m)|n!=&k&&check.files.get(n).map(|v|&v.data)!=Some(&m.data)){
            return Err("Edycja rozmowy naruszyła dane mapy".into());
        }
        Ok(next)
    }
    pub fn propose_conversation(&self,name:&str,lines:&[super::conversations::Line])->crate::Result<State>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;let k=key(&s.grid,"conv");
        if s.mission.conversation_error.is_some(){return Err("Nie można zmieniać uszkodzonych rozmów".into());}
        for line in lines{
            let o=&s.mission.objects[object_pos(s,line.speaker)?];
            if !o.selectable()||!class::is_unit(o.class){return Err("Rozmówca musi być istniejącą jednostką".into());}
        }
        let raw=archive.files.get(&k).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let bytes=super::conversations::append(raw,name,lines)?;
        let next=self.rewrite(&archive,BTreeMap::from([(k.clone(),bytes.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&k)?!=bytes.as_slice()||next.mission.conversation_error.is_some()||
            next.mission.conversations.len()!=s.mission.conversations.len()+1||
            next.mission.conversations.last().is_none_or(|c|c.name!=name)||
            next.mission.script!=s.mission.script||next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b))||
            archive.files.iter().any(|(n,m)|n!=&k&&check.files.get(n).map(|v|&v.data)!=Some(&m.data)){
            return Err("Silnik nie potwierdził rozmowy".into());
        }
        Ok(next)
    }
    fn validate_trigger(&self,trigger:&super::triggers::Trigger)->crate::Result<()>{
        use super::triggers::{TriggerWhen,TriggerAction};
        let s=&self.state;
        if let TriggerAction::Conversation(name)=&trigger.action{
            if s.mission.conversation_error.is_some()||s.mission.conversations.iter().filter(|c|c.name.eq_ignore_ascii_case(name)).count()!=1{return Err("Wybierz istniejącą jednoznaczną rozmowę".into());}
        }
        if let TriggerAction::Story{image,sound,music,..}=&trigger.action{
            let lists=self.story_assets()?;
            for (name,list) in [image,sound,music].into_iter().zip(&lists){
                if !list.contains(name){return Err("Wybierz istniejący zasób mapy".into());}
            }
        }
        if let TriggerWhen::Destroyed(id)|TriggerWhen::Exists(id)=trigger.when{
            let i=object_pos(s,id)?;
            if !s.mission.objects[i].selectable()||s.mission.objects[i].health==0{return Err("Wskaż istniejący obiekt".into());}
        }
        if let TriggerWhen::GroupDestroyed{ids,..}=&trigger.when{
            if ids.len()<2{return Err("Zaznacz przynajmniej dwa obiekty".into());}
            for &id in ids{
                let o=&s.mission.objects[object_pos(s,id)?];
                if !o.selectable()||o.health==0||!(class::is_unit(o.class)||o.building()){return Err("Wskaż istniejące jednostki lub budynki".into());}
            }
        }
        if let TriggerWhen::KingdomOutcome{player,..}=trigger.when{
            if !(1..=8).contains(&player)||!s.mission.kingdoms.get(player as usize-1).is_some_and(|k|k.active){return Err("Wybierz aktywne królestwo".into());}
        }
        let area=match &trigger.when{
            TriggerWhen::InArea{id,rect}=>Some((std::slice::from_ref(id),rect)),
            TriggerWhen::GroupInArea{ids,rect,..}=>Some((ids.as_slice(),rect)),
            _=>None,
        };
        if let Some((ids,rect))=area{
            for &id in ids{
                let i=object_pos(s,id)?;
                let o=&s.mission.objects[i];
                if !o.selectable()||o.health==0||!class::is_unit(o.class){return Err("Wskaż istniejące jednostki".into());}
            }
            if rect.iter().any(|&v|v as usize>=s.grid.side as usize){return Err("Obszar zdarzenia poza mapą".into());}
        }
        if let TriggerAction::Status{kingdom,..}=&trigger.action{
            if !(1..=8).contains(kingdom)||!s.mission.kingdoms.get(*kingdom as usize-1).is_some_and(|k|k.active){return Err("Wybierz aktywne królestwo".into());}
        }
        if let TriggerAction::Destroy{ids}|TriggerAction::Lock{ids,..}=&trigger.action{
            for &id in ids{
                let o=&s.mission.objects[object_pos(s,id)?];
                if !o.selectable()||o.health==0||!(class::is_unit(o.class)||o.building())||
                    matches!(&trigger.action,TriggerAction::Lock{..})&&!class::is_unit(o.class){return Err("Nieprawidłowy obiekt akcji".into());}
            }
        }
        if let TriggerAction::Diplomacy{from,to,..}=&trigger.action{
            if from==to||[*from,*to].iter().any(|&p|!(1..=8).contains(&p)||!s.mission.kingdoms.get(p as usize-1).is_some_and(|k|k.active)){
                return Err("Wybierz dwa różne aktywne królestwa".into());
            }
        }
        if let TriggerAction::Win(p)|TriggerAction::Lose(p)=&trigger.action{
            if *p==0||!s.mission.kingdoms.get(*p as usize-1).is_some_and(|k|k.active){
                return Err("Wybierz aktywne królestwo".into());
            }
        }
        if let TriggerAction::Owner{ids,owner}=&trigger.action{
            if !(1..=8).contains(owner)||!s.mission.kingdoms.get(*owner as usize-1).is_some_and(|k|k.active){
                return Err("Wybierz aktywne królestwo".into());
            }
            for &id in ids{
                let i=object_pos(s,id)?;
                let o=&s.mission.objects[i];
                if !o.selectable()||o.health==0||!(class::is_unit(o.class)||o.building()){
                    return Err("Wskaż istniejące jednostki lub budynki".into());
                }
            }
        }
        if let TriggerAction::Attack{ids,target}=&trigger.action{
            let target_object=&s.mission.objects[object_pos(s,*target)?];
            if !target_object.selectable()||target_object.health==0||!(class::is_unit(target_object.class)||target_object.building())||ids.contains(target){
                return Err("Wskaż istniejący cel ataku poza oddziałem".into());
            }
            for &id in ids{
                let o=&s.mission.objects[object_pos(s,id)?];
                if !o.selectable()||o.health==0||!class::is_unit(o.class){return Err("Rozkaz wymaga istniejących jednostek".into());}
            }
        }
        if let TriggerAction::Move{ids,rect}|TriggerAction::Patrol{ids,rect}=&trigger.action{
            for &id in ids{
                let i=object_pos(s,id)?;
                let o=&s.mission.objects[i];
                if !o.selectable()||o.health==0||!class::is_unit(o.class){return Err("Rozkaz wymaga istniejących jednostek".into());}
            }
            if rect.iter().any(|&v|v as usize>=s.grid.side as usize){return Err("Cel rozkazu poza mapą".into());}
        }
        self.validate_spawn(&trigger.action)?;
        Ok(())
    }
    pub fn propose_trigger(&self,trigger:&super::triggers::Trigger)->crate::Result<State>{
        self.validate_trigger(trigger)?;
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        use super::triggers;
        let hn=key(&s.grid,"header");let en=key(&s.grid,"events");let an=key(&s.grid,"actions");let rn=key(&s.grid,"rules");
        let member=|k:&[u8]|archive.files.get(k).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=triggers::append(data(&archive,&hn)?,member(&en),member(&an),member(&rn),trigger)?;
        self.rewrite_trigger(&archive,result)
    }
    pub fn trigger_steps(&self)->crate::Result<Vec<(String,Vec<(String,String)>)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::editable_steps(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn propose_trigger_step(&self,rule:&str,name:&str,edit:super::triggers::StepEdit)->crate::Result<State>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::edit_step(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),rule,name,edit)?;
        self.rewrite_trigger(&archive,result)
    }
    pub fn trigger_chain_choices(&self)->crate::Result<Vec<(String,String)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::chain_choices(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn propose_append_trigger_action(&self,rule:&str,action:&super::triggers::TriggerAction)->crate::Result<State>{
        self.validate_trigger(&super::triggers::Trigger{when:super::triggers::TriggerWhen::Start,action:action.clone()})?;
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::append_to_rule(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),rule,action)?;
        self.rewrite_trigger(&archive,result)
    }
    pub fn campaign_transition_choices(&self)->crate::Result<Vec<(String,String)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::transition_choices(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),s.mission.player())
    }
    pub fn campaign_link(&self,rule:&str,target:&str)->crate::Result<Vec<u8>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::replace_win_with_transition(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),rule,s.mission.player(),target)?;
        Ok(self.rewrite_trigger(&archive,result)?.bytes)
    }
    pub fn trigger_quest_choices(&self)->crate::Result<Vec<(String,String)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::quest_choices(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn editable_trigger_messages(&self)->crate::Result<Vec<(String,String)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::editable_messages(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn propose_trigger_message(&self,name:&str,message:&str)->crate::Result<State>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::edit_message(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),name,message)?;
        self.rewrite_trigger(&archive,result)
    }
    pub fn editable_trigger_timers(&self)->crate::Result<Vec<(String,u32)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::editable_timers(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn propose_trigger_timer(&self,name:&str,seconds:u32)->crate::Result<State>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::edit_timer(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),name,seconds)?;
        self.rewrite_trigger(&archive,result)
    }
    fn validate_spawn(&self,action:&super::triggers::TriggerAction)->crate::Result<()>{
        use super::triggers::TriggerAction;
        let s=&self.state;
        if let TriggerAction::Spawn{class,count:_,owner,nation,rect}=action{
            if *owner==0||!s.mission.kingdoms.get(*owner as usize-1).is_some_and(|k|k.active){
                return Err("Wybierz aktywne królestwo".into());
            }
            if !super::templates::nation_class_allowed(*nation,*class as usize)||!world::class::is_unit(*class as usize){
                return Err("Klasa jednostki niedostępna dla wybranej nacji".into());
            }
            if rect.iter().any(|&v|v as usize>=s.grid.side as usize){
                return Err("Obszar posiłków poza mapą".into());
            }
        }
        Ok(())
    }
    pub fn editable_trigger_spawns(&self)->crate::Result<Vec<(String,super::triggers::TriggerAction)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::editable_spawns(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn propose_trigger_spawn(&self,name:&str,action:&super::triggers::TriggerAction)->crate::Result<State>{
        self.validate_spawn(action)?;
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::edit_spawn(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),name,action)?;
        self.rewrite_trigger(&archive,result)
    }
    pub fn removable_triggers(&self)->crate::Result<Vec<(String,String)>>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        super::triggers::removable_triggers(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"))
    }
    pub fn propose_remove_trigger(&self,name:&str)->crate::Result<State>{
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let member=|suffix:&str|archive.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let result=super::triggers::remove_trigger(data(&archive,&key(&s.grid,"header"))?,member("events"),member("actions"),member("rules"),name)?;
        self.rewrite_trigger(&archive,result)
    }
    fn rewrite_trigger(&self,archive:&hpfs::Archive,result:super::triggers::Members)->crate::Result<State>{
        let s=&self.state;
        let changes=BTreeMap::from([(key(&s.grid,"header"),result.header),(key(&s.grid,"events"),result.events),(key(&s.grid,"actions"),result.actions),(key(&s.grid,"rules"),result.rules)]);
        let next=self.rewrite(archive,changes.clone())?;
        let check=hpfs::read(&next.bytes)?;
        if archive.files.iter().any(|(k,m)|!changes.contains_key(k)&&check.files.get(k).map(|v|&v.data)!=Some(&m.data))||
            changes.iter().any(|(k,m)|check.files.get(k).map(|v|&v.data)!=Some(m))||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Naruszono dane mapy przy zapisie wyzwalacza".into());
        }
        let counts=crate::script::counts(&changes[&key(&s.grid,"header")]);
        if next.mission.script.rules.len()!=counts[0]as usize||next.mission.script.actions.len()!=counts[1]as usize||
            next.mission.script.events.len()!=counts[2]as usize{return Err("Silnik nie wczytał wyzwalacza".into());}
        Ok(next)
    }
    pub fn scenario_report(&self)->crate::Result<String>{
        use std::fmt::Write as _;
        let s=&self.state;let a=hpfs::read(&s.bytes)?;
        let h=data(&a,&key(&s.grid,"header"))?;
        let counts=crate::script::counts(h);
        let member=|suffix:&str|a.files.get(&key(&s.grid,suffix)).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let mut report=format!("ZDARZENIA: {} | AKCJE: {} | REGUŁY: {}\n",counts[2],counts[1],counts[0]);
        for suffix in ["events","actions","rules"]{
            let _=writeln!(report,".{suffix}: {} bajtów",member(suffix).len());
        }
        match crate::script::Script::parse(counts,member("events"),member("actions"),member("rules")){
            Ok(script)=>{
                let _=writeln!(report,"\nOdczyt silnika: {} zdarzeń, {} akcji, {} reguł.\n",script.events.len(),script.actions.len(),script.rules.len());
                // Bound the text while formatting, even for large maps.
                struct Limited{ text:String,remaining:usize }
                impl std::fmt::Write for Limited{
                    fn write_str(&mut self,s:&str)->std::fmt::Result{
                        if s.len()>self.remaining{return Err(std::fmt::Error);}
                        self.text.push_str(s);self.remaining-=s.len();Ok(())
                    }
                }
                let mut out=Limited{text:String::new(),remaining:24000};
                for (i,event) in script.events.iter().enumerate(){
                    if writeln!(out,"Zdarzenie {}: {event:?}",i+1).is_err(){break;}
                }
                for (i,action) in script.actions.iter().enumerate(){
                    if writeln!(out,"Akcja {}: {action:?}",i+1).is_err(){break;}
                }
                for (i,rule) in script.rules.iter().enumerate(){
                    if writeln!(out,"Reguła {}: {rule:?}",i+1).is_err(){break;}
                }
                report.push_str(&out.text);
                if out.remaining<24000{report.push_str("\nPodgląd tekstowy ograniczony do 24 kB. Dane mapy nie są zmieniane.\n");}
            }
            Err(err)=>{let _=writeln!(report,"\nNie można odczytać skryptu: {err:?}.\nEdycja wyzwalaczy jest niedostępna; dane pozostają nienaruszone.");}
        }
        Ok(report)
    }
    /// Snapshot is independent of selection, subsequent source edits and undo.
    pub fn copy_selection(&self,ids:&[u16],tree_cells:&[[u16;2]])->crate::Result<Clipboard>{
        if ids.len().saturating_add(tree_cells.len())>MAX_CLIPBOARD_ITEMS||ids.is_empty()&&tree_cells.is_empty(){
            return Err("Zaznacz 1–4096 elementów".into());
        }
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        known_identity_ids(s,&archive)?;
        let mut expanded=ids.to_vec();
        let initial=ids.iter().copied().collect::<std::collections::BTreeSet<_>>();
        let mut inventory=Vec::new();
        for &[h,j] in &s.mission.initial_inventory{
            if initial.contains(&h){
                if !expanded.contains(&j){expanded.push(j);}
                inventory.push([h,j]);
            }else if initial.contains(&j){return Err("Skopiuj także jednostkę, do której przypisano przedmiot".into());}
        }
        if expanded.len().saturating_add(tree_cells.len())>MAX_CLIPBOARD_ITEMS{return Err("Za dużo obiektów razem z wyposażeniem".into());}
        let ids=expanded.as_slice();
        let recs=records::decode(data(&archive,&key(&s.grid,"objects"))?,data(&archive,&key(&s.grid,"header"))?)?;
        let mut objects=Vec::new();let mut records=Vec::new();let mut trees=Vec::new();
        let mut seen=std::collections::BTreeSet::new();
        for &id in ids{
            let i=object_pos(s,id)?;
            if !seen.insert(id){return Err("Powtórzony obiekt w zaznaczeniu".into());}
            let o=&s.mission.objects[i];let mut r=recs.get(i).ok_or("Brak rekordu WMP")?.clone();
            // The native reader normalizes owner 255 to owner 0.
            if r.payload[12]==255&&o.owner==0{r.payload[12]=0;}
            if !copy_record_safe(&r,o){return Err(format!("Nieobsługiwany rekord #{} ({}); schowek bez zmian",id,o.class_name()).into());}
            objects.push(o.clone());records.push(r);
        }
        let mut cells=std::collections::BTreeSet::new();
        for &cell in tree_cells{
            if cell.iter().any(|&v|v as usize>=s.grid.side)||!cells.insert(cell){return Err("Nieprawidłowe zaznaczenie drzew".into());}
            let value=(s.grid.cells[cell[1]as usize*s.grid.side+cell[0]as usize]>>11)as u8;
            if value==0{return Err("Brak drzewa na wybranym polu".into());}
            trees.push((cell,value));
        }
        let anchor=objects.iter().map(|o|[o.x,o.y]).chain(trees.iter().map(|(c,_)|*c)).fold([u16::MAX;2],|a,b|[a[0].min(b[0]),a[1].min(b[1])]);
        Ok(Clipboard{anchor,objects,records,trees,inventory})
    }
    /// Same in-memory placement validator for preview and committed paste.
    /// No WMP serialization or GPU assets are created while moving the cursor.
    fn paste_layout(&self,clip:&Clipboard,to:[u16;2],lib:&ObjectLibrary)->crate::Result<(MissionWorld,MapGrid,Vec<records::Record>,Vec<u16>)>{
        let reserved=super::triggers::clipboard_ids_from_script(&self.state.mission.script);
        self.paste_layout_checked(clip,to,&reserved,|o|lib.cell_footprint(o),|g,m,i,c|crate::gameplay::editor_can_move(g,m,lib,i,c))
    }
    fn paste_layout_checked(&self,clip:&Clipboard,to:[u16;2],reserved:&std::collections::BTreeSet<u16>,footprint:impl Fn(&MapObject)->[usize;2],can_move:impl Fn(&MapGrid,&MissionWorld,usize,[u16;2])->bool)->crate::Result<(MissionWorld,MapGrid,Vec<records::Record>,Vec<u16>)>{
        if clip.is_empty()||clip.len()>MAX_CLIPBOARD_ITEMS||clip.records.len()!=clip.objects.len(){return Err("Nieprawidłowy schowek".into());}
        let s=&self.state;let mut mission=s.mission.clone();let mut grid=s.grid.clone();
        let used=mission.objects.iter().map(|o|o.id).chain(reserved.iter().copied()).collect::<std::collections::BTreeSet<_>>();
        let first=used.iter().copied().filter(|&v|v<0xfc17).max().unwrap_or(0).saturating_add(1);
        let ids=(first..0xfc17).chain(1..first.min(0xfc17)).filter(|v|!used.contains(v)).take(clip.objects.len()).collect::<Vec<_>>();
        if ids.len()!=clip.objects.len(){return Err("Brak wolnych ID dla całej grupy".into());}
        let mut records=Vec::with_capacity(ids.len());let start=mission.objects.len();
        for ((o,r),&id) in clip.objects.iter().zip(&clip.records).zip(&ids){
            let mut o=o.clone();let mut r=r.clone();
            let cell=shifted_cell([o.x,o.y],clip.anchor,to,grid.side)?;
            if (1..=8).contains(&o.owner)&&!mission.kingdoms.get(o.owner as usize-1).is_some_and(|k|k.active){return Err("Właściciel kopii nie jest aktywny".into());}
            o.id=id;o.x=cell[0];o.y=cell[1];
            put_word(&mut o.data,14,id);put_cell(&mut o.data,cell);
            put_word(&mut r.payload,14,id);put_cell(&mut r.payload,cell);
            if o.class==class::GROUND_OBJECT&&r.payload.len()==116{
                for p in [&mut o.data,&mut r.payload]{put_word(p,102,cell[0]*32);put_word(p,104,cell[1]*32);}
            }
            mission.objects.push(o);records.push(r);
        }
        let mut tree_indices=Vec::new();
        for &(cell,image) in &clip.trees{
            let cell=shifted_cell(cell,clip.anchor,to,grid.side)?;
            let index=cell[1]as usize*grid.side+cell[0]as usize;
            if grid.cells[index]>>11!=0{return Err("Na docelowym polu rośnie już drzewo".into());}
            tree_indices.extend(super::paint::tree(&mut grid,cell,image)?);
        }
        // Trees must not cover an existing or newly copied object's footprint.
        for o in &mission.objects{
            if class::is_marker(o.class){continue;}
            let [w,h]=if o.building()||matches!(o.class,class::RES_GOLD|class::RES_STONE){footprint(o)}
                else if o.class==class::FISHPATCH{[2,2]}else if class::is_unit(o.class){world::unit_cells(o.class)}else{[1,1]};
            if tree_indices.iter().any(|&i|{let (x,y)=(i%grid.side,i/grid.side);x>=o.x as usize&&y>=o.y as usize&&x<(o.x as usize).saturating_add(w)&&y<(o.y as usize).saturating_add(h)}){
                return Err("Kopiowane drzewo koliduje z obiektem".into());
            }
        }
            // The general standing-object occupancy intentionally excludes
        // carried items. A pasted ground item still needs its own free cell.
        let mut item_cells=std::collections::BTreeMap::new();
        for (i,o) in mission.objects.iter().enumerate(){
            if (o.item()||o.class==class::RESITEM)&&o.selectable(){
                let count=item_cells.entry([o.x,o.y]).or_insert(0usize);*count+=1;
                if i>=start&&*count>1{return Err("Na docelowym polu leży już przedmiot".into());}
            }
        }
        for i in start..mission.objects.len(){let o=&mission.objects[i];if !can_move(&grid,&mission,i,[o.x,o.y]){return Err("Grupa koliduje z obiektami lub nie mieści się na terenie".into());}}
        Ok((mission,grid,records,ids))
    }
    pub fn clipboard_can_paste(&self,clip:&Clipboard,to:[u16;2],lib:&ObjectLibrary)->bool{
        // The script guard is checked before starting paste mode and again at
        // commit; the cheap hover path only validates layout.
        // Avoid thousands of full-map occupancy scans per cursor movement.
        // Large groups show a provisional green preview when in bounds;
        // every member still passes the exact validator before committing.
        if clip.len()>128{
            return clip.objects.iter().all(|o|shifted_cell([o.x,o.y],clip.anchor,to,self.state.grid.side).is_ok())&&
                clip.trees.iter().all(|(c,_)|shifted_cell(*c,clip.anchor,to,self.state.grid.side).is_ok());
        }
        self.paste_layout(clip,to,lib).is_ok()
    }
    pub fn clipboard_paste_allowed(&self)->crate::Result<()>{
        clipboard_script_ids(&self.state,&hpfs::read(&self.state.bytes)?)?;Ok(())
    }
    pub fn propose_paste(&self,clip:&Clipboard,to:[u16;2],lib:&ObjectLibrary)->crate::Result<(State,Vec<u16>)>{
        self.propose_paste_checked(clip,to,Some(lib),|o|lib.cell_footprint(o),|g,m,i,c|crate::gameplay::editor_can_move(g,m,lib,i,c))
    }
    fn propose_paste_checked(&self,clip:&Clipboard,to:[u16;2],library:Option<&ObjectLibrary>,footprint:impl Fn(&MapObject)->[usize;2],can_move:impl Fn(&MapGrid,&MissionWorld,usize,[u16;2])->bool)->crate::Result<(State,Vec<u16>)>{
        let s=&self.state;let a=hpfs::read(&s.bytes)?;
        let reserved=clipboard_script_ids(s,&a)?;
        let (mut expected,grid,new_records,ids)=self.paste_layout_checked(clip,to,&reserved,footprint,can_move)?;
        let on=key(&s.grid,"objects");let hn=key(&s.grid,"header");let tn=key(&s.grid,"tiles");
        let header=data(&a,&hn)?;
        let mut recs=records::decode(data(&a,&on)?,header)?;
        recs.extend(new_records);
        // Keep wall connections consistent with the exact native wall engine.
        if clip.objects.iter().any(|o|matches!(o.class,class::WALL_STONE|class::WALL_WOOD|class::GATE_STONE|class::GATE_WOOD)){
            let lib=library.ok_or("Brak biblioteki murów")?;
            let mut refreshed=expected.clone();refreshed.refresh_walls(lib,grid.side);
            let mut old=s.mission.clone();old.refresh_walls(lib,grid.side);
            for ((r,o),new) in recs.iter_mut().zip(&mut expected.objects).zip(&refreshed.objects){
                if !matches!(o.class,class::WALL_STONE|class::WALL_WOOD){continue;}
                if old.objects.iter().find(|p|p.id==o.id).is_some_and(|p|p.word(56)==new.word(56)&&p.x==o.x&&p.y==o.y){continue;}
                if r.payload.len()<58||new.data.len()<58{return Err("Niepełny rekord muru".into());}
                r.payload[16..18].copy_from_slice(&new.data[16..18]);
                r.payload[56..58].copy_from_slice(&new.data[56..58]);*o=new.clone();
            }
        }
        let (objects,h)=records::encode(&recs,header)?;
        let mut changes=BTreeMap::new();
        if !ids.is_empty(){changes.insert(on,objects);changes.insert(hn,h);}
        let ek=key(&s.grid,"objext");
        let mut ext=a.files.get(&ek).map(|m|m.data.clone()).unwrap_or_default();
        let original_ext=ext.clone();
        for (o,&id) in clip.objects.iter().zip(&ids){
            let identity=super::hero::Identity::from_object(o);
            if identity==Default::default(){continue;}
            for path in [&identity.portrait,&identity.portrait_large]{
                if !path.is_empty()&&!a.files.contains_key(path.replace('\\',"/").to_ascii_lowercase().as_bytes()){
                    return Err("Portret kopii nie istnieje w mapie; odtwórz zasób lub skopiuj ponownie".into());
                }
            }
            ext=super::hero::patch(&ext,id,&identity)?;
        }
        if ext!=original_ext{changes.insert(ek,ext);}
        if !clip.inventory.is_empty(){
            let remap=clip.objects.iter().zip(&ids).map(|(o,id)|(o.id,*id)).collect::<BTreeMap<_,_>>();
            for [h,j] in &clip.inventory{
                expected.initial_inventory.push([*remap.get(h).ok_or("Brak jednostki kopii")?,*remap.get(j).ok_or("Brak przedmiotu kopii")?]);
            }
            super::inventory::resolve(&expected,&expected.initial_inventory)?;
            changes.insert(key(&s.grid,"otinventory"),super::inventory::encode(&expected.initial_inventory)?);
        }
        if grid.cells!=s.grid.cells{changes.insert(tn,grid.cells.iter().flat_map(|v|v.to_le_bytes()).collect());}
        let next=self.rewrite(&a,changes.clone())?;
        let check=hpfs::read(&next.bytes)?;
        if next.grid.cells!=grid.cells||next.grid.side!=grid.side||next.biome!=s.biome||
            next.mission.script!=s.mission.script||next.mission.campaign!=s.mission.campaign||next.mission.initial_inventory!=expected.initial_inventory||
            next.mission.objects.len()!=expected.objects.len()||next.mission.objects.iter().zip(&expected.objects).any(|(a,b)|!same_object(a,b))||
            a.files.iter().any(|(k,m)|!changes.contains_key(k)&&check.files.get(k).map(|v|&v.data)!=Some(&m.data))||
            changes.iter().any(|(k,v)|check.files.get(k).map(|m|&m.data)!=Some(v)){
            return Err("Silnik nie potwierdził całej kopii; nic nie zmieniono".into());
        }
        Ok((next,ids))
    }
    /// Group edits are atomic, with a single undo snapshot. A move is
    /// validated against the final arrangement, not the old positions.
    pub fn propose_group(&self,ids:&[u16],delta:Option<[i32;2]>,lib:&ObjectLibrary)->crate::Result<State>{
        self.propose_group_checked(ids,delta,|grid,mission,i,cell|crate::gameplay::editor_can_move(grid,mission,lib,i,cell))
    }
    fn propose_group_checked(&self,ids:&[u16],delta:Option<[i32;2]>,can_move:impl Fn(&MapGrid,&MissionWorld,usize,[u16;2])->bool)->crate::Result<State>{
        if ids.is_empty()||ids.len()>512{return Err("Wybierz od 1 do 512 obiektów".into());}
        let s=&self.state;let a=hpfs::read(&s.bytes)?;no_scripts(s,&a)?;
        if delta.is_none()&&s.mission.initial_inventory.iter().any(|pair|pair.iter().any(|id|ids.contains(id))){
            return Err("Najpierw usuń przypisania wyposażenia zaznaczonych obiektów".into());
        }
        if delta.is_none()&&ids.iter().any(|id|known_identity_ids(s,&a).is_ok_and(|set|set.contains(id))){
            return Err("Grupa zawiera opisane obiekty; usuwanie chronione".into());
        }
        let on=key(&s.grid,"objects");let hn=key(&s.grid,"header");
        let header=data(&a,&hn)?;
        let mut recs=records::decode(data(&a,&on)?,header)?;
        let mut indices=std::collections::BTreeSet::new();
        for &id in ids{
            let i=object_pos(s,id)?;
            if !indices.insert(i){return Err("Powtórzony obiekt w grupie".into());}
            let o=&s.mission.objects[i];let r=recs.get(i).ok_or("Brak rekordu")?;
            if !o.selectable()||
                r.id()?!=id||r.class()?!=o.class||r.payload!=o.data||
                r.payload.len()!=56||!templates::supported_layout(o.class)||
                !safe_remove(r){
                return Err("Grupa zawiera nieobsługiwany rekord; nic nie zmieniono".into());
            }
        }
        let mut expected=s.mission.clone();
        if let Some([dx,dy])=delta{
            for &i in &indices{
                let o=&mut expected.objects[i];
                let x=i64::from(o.x)+i64::from(dx);let y=i64::from(o.y)+i64::from(dy);
                if x<0||y<0||x>=s.grid.side as i64||y>=s.grid.side as i64{return Err("Grupa wychodzi poza mapę".into());}
                let cell=[x as u16,y as u16];
                o.x=cell[0];o.y=cell[1];put_cell(&mut o.data,cell);put_cell(&mut recs[i].payload,cell);
            }
            for &i in &indices{
                let o=&expected.objects[i];
                if !can_move(&s.grid,&expected,i,[o.x,o.y]){
                    return Err("Grupa nie mieści się na docelowym terenie".into());
                }
            }
        }else{
            // Same reference safety as the existing single-object delete.
            if recs.iter().any(|r|!safe_remove(r)){return Err("Usuwanie zablokowane: nieznane odwołania".into());}
            for &i in indices.iter().rev(){recs.remove(i);expected.objects.remove(i);}
        }
        let (objects,h)=records::encode(&recs,header)?;
        let next=self.rewrite(&a,BTreeMap::from([(on.clone(),objects.clone()),(hn.clone(),h.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&on)?!=objects.as_slice()||data(&check,&hn)?!=h.as_slice()||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=expected.objects.len()||
            next.mission.objects.iter().zip(&expected.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Silnik nie potwierdził operacji grupowej".into());
        }
        Ok(next)
    }
    /// Edit only constructor-backed common unit/building records. Unknown
    /// extensions, named/scripted objects and ambiguous IDs remain read-only.
    pub fn propose_import_portrait(&self,id:u16,size:usize,bytes:Vec<u8>)->crate::Result<State>{
        let mut identity=self.object_identity(id)?;
        if !matches!(size,48|96)||bytes.len()>1024*1024{return Err("Wymagany BMP 48×48 lub 96×96".into());}
        let bitmap=crate::bitmap::Bitmap::decode(&bytes,false)?;
        if bitmap.width as usize!=size||bitmap.height as usize!=size{return Err("Niewłaściwy rozmiar portretu".into());}
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;
        let name=(1..=65535).map(|i|format!("userotportrait_{id}_{size}_{i}.bmp"))
            .find(|name|!archive.files.contains_key(name.as_bytes())).ok_or("Brak wolnej nazwy portretu")?;
        if size==48{identity.portrait=name.clone();}else{identity.portrait_large=name.clone();}
        let k=key(&s.grid,"objext");
        let raw=archive.files.get(&k).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let ext=super::hero::patch(raw,id,&identity)?;
        let next=self.rewrite(&archive,BTreeMap::from([(k.clone(),ext.clone())]))?;
        let next=decode(hpfs::set_root_member(&next.bytes,&name,bytes.clone())?)?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&k)?!=ext.as_slice()||data(&check,name.as_bytes())?!=bytes.as_slice()||
            next.mission.script!=s.mission.script||next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            archive.files.iter().any(|(n,m)|n!=&k&&check.files.get(n).map(|v|&v.data)!=Some(&m.data)){
            return Err("Import portretu naruszył dane mapy".into());
        }
        let i=object_pos(s,id)?;
        for (j,(before,after)) in s.mission.objects.iter().zip(&next.mission.objects).enumerate(){
            let mut expected=before.clone();
            if i==j{expected.portrait=identity.portrait.clone();expected.portrait_large=identity.portrait_large.clone();}
            if !same_object(&expected,after){return Err("Silnik nie potwierdził portretu".into());}
        }
        let c=Container::from_bytes(next.bytes.clone())?;
        let portraits=crate::game::portraits(&c,&next.mission);
        if !portraits.contains_key(&name.to_ascii_uppercase()){return Err("Silnik nie odczytał portretu".into());}
        Ok(next)
    }
    pub fn portrait_choices(&self,size:usize)->crate::Result<Vec<String>>{
        if !matches!(size,48|96){return Err("Nieobsługiwany rozmiar portretu".into());}
        let a=hpfs::read(&self.state.bytes)?;
        let mut names=Vec::new();
        for (k,m) in &a.files{
            let Ok(name)=std::str::from_utf8(k)else{continue;};
            if !name.ends_with(".bmp")||name.len()>63||m.data.len()>1024*1024{continue;}
            if let Ok(b)=crate::bitmap::Bitmap::decode(&m.data,false){
                if b.width as usize==size&&b.height as usize==size{names.push(name.to_owned());}
            }
        }
        Ok(names)
    }
    pub fn object_identity(&self,id:u16)->crate::Result<super::hero::Identity>{
        let s=&self.state;let o=&s.mission.objects[object_pos(s,id)?];
        if !o.selectable()||!(class::is_unit(o.class)||o.building()){return Err("Wskaż jednostkę lub budynek".into());}
        let a=hpfs::read(&s.bytes)?;let k=key(&s.grid,"objext");
        let raw=a.files.get(&k).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let value=super::hero::read(raw,id)?;
        if value!=super::hero::Identity::from_object(o){return Err("Rozszerzenie różni się od odczytu silnika".into());}
        Ok(value)
    }
    pub fn propose_identity(&self,id:u16,value:&super::hero::Identity)->crate::Result<State>{
        let old=self.object_identity(id)?;
        for (before,after,size) in [(&old.portrait,&value.portrait,48),(&old.portrait_large,&value.portrait_large,96)]{
            if before!=after&&!after.is_empty()&&!self.portrait_choices(size)?.iter().any(|n|n.eq_ignore_ascii_case(after)){
                return Err("Wybierz istniejący portret BMP w odpowiednim rozmiarze".into());
            }
        }
        let s=&self.state;let a=hpfs::read(&s.bytes)?;let k=key(&s.grid,"objext");
        let raw=a.files.get(&k).map(|m|m.data.as_slice()).unwrap_or(&[]);
        let bytes=super::hero::patch(raw,id,value)?;
        let next=self.rewrite(&a,BTreeMap::from([(k.clone(),bytes.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&k)?!=bytes.as_slice()||next.mission.script!=s.mission.script||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            a.files.iter().any(|(n,m)|n!=&k&&check.files.get(n).map(|v|&v.data)!=Some(&m.data)){
            return Err("Zmiana opisu naruszyła dane mapy".into());
        }
        let i=object_pos(s,id)?;
        for (j,(before,after)) in s.mission.objects.iter().zip(&next.mission.objects).enumerate(){
            let mut expected=before.clone();
            if i==j{expected.name=value.name.clone();expected.subtitle=value.subtitle.clone();expected.portrait=value.portrait.clone();expected.portrait_large=value.portrait_large.clone();}
            if !same_object(&expected,after){return Err("Silnik nie potwierdził opisu obiektu".into());}
        }
        Ok(next)
    }
    pub fn propose_initial_inventory(&self,pairs:&[[u16;2]],lib:&ObjectLibrary,catalog:&crate::gameplay::Catalog)->crate::Result<State>{
        let s=&self.state;let a=hpfs::read(&s.bytes)?;
        crate::gameplay::validate_initial_inventory(&s.mission,lib,catalog,pairs)?;
        let k=key(&s.grid,"otinventory");
        let bytes=super::inventory::encode(pairs)?;
        let next=self.rewrite(&a,BTreeMap::from([(k.clone(),bytes.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&k)?!=bytes.as_slice()||next.mission.initial_inventory!=pairs||
            next.mission.script!=s.mission.script||next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b))||
            a.files.iter().any(|(n,m)|n!=&k&&check.files.get(n).map(|v|&v.data)!=Some(&m.data)){
            return Err("Silnik nie potwierdził wyposażenia startowego".into());
        }
        Ok(next)
    }
    pub fn equipment(&self,id:u16)->crate::Result<super::hero::Equipment>{
        let s=&self.state;let o=&s.mission.objects[object_pos(s,id)?];
        if o.class!=class::ITEM_PLUSPLUS||!o.selectable()||o.owner!=0||o.flags!=0{return Err("Wskaż niezależny przedmiot wyposażenia na ziemi".into());}
        let a=hpfs::read(&s.bytes)?;
        let recs=records::decode(data(&a,&key(&s.grid,"objects"))?,data(&a,&key(&s.grid,"header"))?)?;
        let r=recs.get(object_pos(s,id)?).ok_or("Brak rekordu")?;
        if !copy_record_safe(r,o){return Err("Nieobsługiwany rekord przedmiotu".into());}
        super::hero::equipment(&r.payload)
    }
    pub fn propose_equipment(&self,id:u16,value:super::hero::Equipment)->crate::Result<State>{
        self.equipment(id)?;
        let s=&self.state;let a=hpfs::read(&s.bytes)?;let i=object_pos(s,id)?;
        let on=key(&s.grid,"objects");let h=data(&a,&key(&s.grid,"header"))?;
        let mut recs=records::decode(data(&a,&on)?,h)?;
        super::hero::patch_equipment(&mut recs[i].payload,value)?;
        let (objects,header)=records::encode(&recs,h)?;
        if header!=h{return Err("Zmieniono nagłówek".into());}
        let next=self.rewrite(&a,BTreeMap::from([(on.clone(),objects.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&on)?!=objects.as_slice()||next.mission.script!=s.mission.script||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            a.files.iter().any(|(k,m)|k!=&on&&check.files.get(k).map(|v|&v.data)!=Some(&m.data)){
            return Err("Zmiana wyposażenia naruszyła dane mapy".into());
        }
        for (j,(before,after)) in s.mission.objects.iter().zip(&next.mission.objects).enumerate(){
            let mut expected=before.clone();if j==i{super::hero::patch_equipment(&mut expected.data,value)?;}
            if !same_object(&expected,after){return Err("Silnik nie potwierdził wyposażenia".into());}
        }
        Ok(next)
    }
    pub fn campaign_carry(&self,id:u16)->crate::Result<bool>{
        self.unit_level(id)?;
        let o=&self.state.mission.objects[object_pos(&self.state,id)?];
        Ok(o.flags&world::FLAG_CARRIED!=0)
    }
    pub fn propose_campaign_carry(&self,id:u16,enabled:bool)->crate::Result<State>{
        self.campaign_carry(id)?;
        let s=&self.state;let i=object_pos(s,id)?;
        let o=&s.mission.objects[i];
        if enabled&&(o.name.trim().is_empty()||s.mission.objects.iter().enumerate().any(|(j,p)|j!=i&&p.flags&world::FLAG_CARRIED!=0&&p.name.eq_ignore_ascii_case(&o.name))){
            return Err("Bohater kampanii wymaga unikatowej, niepustej nazwy".into());
        }
        let a=hpfs::read(&s.bytes)?;let on=key(&s.grid,"objects");let h=data(&a,&key(&s.grid,"header"))?;
        let mut recs=records::decode(data(&a,&on)?,h)?;
        let flags=if enabled{o.flags|world::FLAG_CARRIED}else{o.flags&!world::FLAG_CARRIED};
        recs[i].payload[4..8].copy_from_slice(&flags.to_le_bytes());
        let (objects,header)=records::encode(&recs,h)?;
        if header!=h{return Err("Zmieniono nagłówek".into());}
        let next=self.rewrite(&a,BTreeMap::from([(on.clone(),objects.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&on)?!=objects.as_slice()||next.mission.script!=s.mission.script||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            a.files.iter().any(|(k,m)|k!=&on&&check.files.get(k).map(|v|&v.data)!=Some(&m.data)){
            return Err("Zmiana flagi kampanii naruszyła dane mapy".into());
        }
        for (j,(before,after)) in s.mission.objects.iter().zip(&next.mission.objects).enumerate(){
            let mut expected=before.clone();if j==i{expected.flags=flags;expected.data[4..8].copy_from_slice(&flags.to_le_bytes());}
            if !same_object(&expected,after){return Err("Silnik nie potwierdził flagi kampanii".into());}
        }
        Ok(next)
    }
    pub fn unit_level(&self,id:u16)->crate::Result<u16>{
        let s=&self.state;let a=hpfs::read(&s.bytes)?;let i=object_pos(s,id)?;
        let o=&s.mission.objects[i];let recs=records::decode(data(&a,&key(&s.grid,"objects"))?,data(&a,&key(&s.grid,"header"))?)?;
        let r=recs.get(i).ok_or("Brak rekordu")?;
        if !o.selectable()||!class::is_unit(o.class)||!templates::supported_layout(o.class)||
            r.id()?!=id||r.class()?!=o.class||r.payload!=o.data||r.payload.len()!=56||
            r.payload[0..2]!=56u16.to_le_bytes(){return Err("Nieobsługiwany rekord jednostki".into());}
        Ok(o.word(28))
    }
    pub fn propose_unit_level(&self,id:u16,level:u16)->crate::Result<State>{
        self.unit_level(id)?;
        let s=&self.state;let a=hpfs::read(&s.bytes)?;let i=object_pos(s,id)?;
        let on=key(&s.grid,"objects");let h=data(&a,&key(&s.grid,"header"))?;
        let mut recs=records::decode(data(&a,&on)?,h)?;
        put_word(&mut recs[i].payload,28,level);
        let (objects,header)=records::encode(&recs,h)?;
        if header!=h{return Err("Zmieniono nagłówek".into());}
        let next=self.rewrite(&a,BTreeMap::from([(on.clone(),objects.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&on)?!=objects.as_slice()||next.mission.script!=s.mission.script||
            next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            a.files.iter().any(|(k,m)|k!=&on&&check.files.get(k).map(|v|&v.data)!=Some(&m.data)){
            return Err("Zmiana poziomu naruszyła dane mapy".into());
        }
        for (j,(before,after)) in s.mission.objects.iter().zip(&next.mission.objects).enumerate(){
            let mut expected=before.clone();if j==i{put_word(&mut expected.data,28,level);}
            if !same_object(&expected,after){return Err("Silnik nie potwierdził poziomu".into());}
        }
        Ok(next)
    }
    pub fn object_stats(&self,id:u16)->crate::Result<ObjectStats>{
        let s=&self.state;let a=hpfs::read(&s.bytes)?;no_scripts(s,&a)?;
        let i=object_pos(s,id)?;
        let o=&s.mission.objects[i];
        let recs=records::decode(data(&a,&key(&s.grid,"objects"))?,data(&a,&key(&s.grid,"header"))?)?;
        let r=recs.get(i).ok_or("Brak rekordu")?;
        if !o.selectable()||
            !templates::supported_layout(o.class)||r.class()?!=o.class||r.id()?!=id||
            r.payload.len()!=56||r.payload!=o.data||
            r.payload[0..2]!=56u16.to_le_bytes()||
            o.flags&!world::wmp_compat::DEFAULT_STATS!=0 {
            return Err("Właściwości tego obiektu są na razie tylko do odczytu".into());
        }
        Ok(ObjectStats::read(&r.payload))
    }
    pub fn propose_object_stats(&self,id:u16,stats:ObjectStats)->crate::Result<State>{
        self.object_stats(id)?;
        let s=&self.state;let a=hpfs::read(&s.bytes)?;
        let on=key(&s.grid,"objects");let hn=key(&s.grid,"header");
        let header=data(&a,&hn)?;
        let i=object_pos(s,id)?;
        let mut recs=records::decode(data(&a,&on)?,header)?;
        stats.patch(&mut recs[i].payload)?;
        let (objects,h)=records::encode(&recs,header)?;
        if h!=header{return Err("Naruszono nagłówek mapy".into());}
        let next=self.rewrite(&a,BTreeMap::from([(on.clone(),objects.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&on)?!=objects.as_slice()||next.grid.cells!=s.grid.cells||
            next.grid.side!=s.grid.side||next.biome!=s.biome||next.mission.objects.len()!=s.mission.objects.len(){
            return Err("Kontrola zapisu właściwości nieudana".into());
        }
        for (j,(before,after)) in s.mission.objects.iter().zip(&next.mission.objects).enumerate(){
            if j!=i{
                if !same_object(before,after){return Err("Zmieniono inny obiekt".into());}
            }else if (before.id,before.class,before.owner,before.civilization,before.x,before.y,before.variant)
                !=(after.id,after.class,after.owner,after.civilization,after.x,after.y,after.variant)||
                after.data!=recs[i].payload||!super::hero::same_identity(before,after)||ObjectStats::read(&after.data)!=stats{
                return Err("Silnik nie potwierdził właściwości".into());
            }
        }
        Ok(next)
    }
    /// One transaction for the full Kingdom Resources dialog. Do not touch
    /// any other kingdom fields, objects, scripts, IDs or original file.
    pub fn propose_resources(&self,values:[[u32;4];8])->crate::Result<State>{
        let s=&self.state;
        let a=hpfs::read(&s.bytes)?;
        no_scripts(s,&a)?;
        let kn=key(&s.grid,"kingdominfo");
        let mut bytes=data(&a,&kn)?.to_vec();
        if bytes.len()!=8*152{return Err("Nieprawidłowe dane graczy".into());}
        for (p,row) in bytes.chunks_exact_mut(152).zip(values){
            for (i,n) in row.into_iter().enumerate(){
                if n>1_000_000_000{return Err("Nieprawidłowa ilość surowca".into());}
                p[68+4*i..72+4*i].copy_from_slice(&n.to_le_bytes());
            }
        }
        let next=self.rewrite(&a,BTreeMap::from([(kn.clone(),bytes.clone())]))?;
        if next.grid.side!=s.grid.side||next.grid.cells!=s.grid.cells||next.biome!=s.biome||
            next.mission.objects.len()!=s.mission.objects.len()||
            next.mission.objects.iter().zip(&s.mission.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Zmiana surowców naruszyła dane mapy".into());
        }
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&kn)?!=bytes.as_slice()||
            next.mission.kingdoms.len()!=8||
            next.mission.kingdoms.iter().zip(values).any(|(k,v)|k.resources!=v){
            return Err("Kontrola surowców przez silnik nieudana".into());
        }
        Ok(next)
    }
    pub fn save_as(&self,path:&Path)->crate::Result<()>{
        let expected=&self.state;
        let container = Container::from_bytes(expected.bytes.clone())?;
        let registry = world::mod_objects::active();
        let requirements = world::wmp_compat::Requirements::read(&container, registry)?;
        let manifest = requirements.with_objects(&expected.mission, registry)?;
        let bytes = hpfs::set_root_member(&expected.bytes, world::wmp_compat::MEMBER, manifest)?;
        save::save_new(path,&bytes,|b|{
            let checked=decode(b.to_vec()).map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e.to_string()))?;
            if checked.grid.cells!=expected.grid.cells || checked.grid.side!=expected.grid.side ||
                checked.mission.script!=expected.mission.script ||
                !super::technology::same_rules(&checked.mission,&expected.mission) ||
                !super::ai_settings::same_ai(&checked.mission,&expected.mission) ||
                checked.mission.initial_inventory!=expected.mission.initial_inventory ||
                checked.mission.objects.len()!=expected.mission.objects.len() ||
                checked.mission.objects.iter().zip(&expected.mission.objects).any(|(a,b)|!same_object(a,b)){
                return Err(io::Error::new(io::ErrorKind::InvalidData,"Kontrola zapisu nieudana"));
            }
            Ok(())
        })?;
        Ok(())
    }
}
/// Do not paint through an object footprint (including neutral objects).
fn free_terrain(s:&State,lib:&ObjectLibrary,changed:&[usize])->EditResult<()> {
    let side=s.grid.side;
    for o in &s.mission.objects{
        if world::class::is_marker(o.class){continue;}
        let [w,h]=if o.building()||matches!(o.class,class::RES_GOLD|class::RES_STONE){lib.cell_footprint(o)}
            else if class::is_unit(o.class){world::unit_cells(o.class)}else if o.class==class::FISHPATCH{[2,2]}else{[1,1]};
        if changed.iter().any(|&i|{
            let (x,y)=(i%side,i/side);
            x>=o.x as usize&&y>=o.y as usize&&x<(o.x as usize).saturating_add(w)&&y<(o.y as usize).saturating_add(h)
        }){return Err("Nie maluj terenu pod obiektem");}
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn editor_workspace_history_bound(){
        let mut h=Vec::new();
        for i in 0..100u8{Workspace::push(&mut h,vec![i]);}
        assert_eq!(h.len(),HISTORY_COUNT);
        assert_eq!(h.last().unwrap(),&vec![99]);
    }
    #[test]
    fn editor_workspace_plain_record_guard(){
        let mut p=vec![0;56];
        put_word(&mut p,0,56);put_word(&mut p,2,1);p[12]=1;p[13]=4;put_word(&mut p,14,1);
        let mut r=records::Record{marker:0,code:2<<16,payload:p};
        assert!(safe_remove(&r));
        r.payload[30]=1;assert!(!safe_remove(&r));
        r.payload[30]=0;r.payload.resize(88,0);assert!(!safe_remove(&r));
    }
}

#[cfg(test)]
mod native_resource_tests{
    use super::*;
    #[test]
    fn editor_native_dialog_resources_transaction(){
        let raw=super::super::newmap::create(64,"grass").unwrap();
        let mut doc=Workspace::open(raw.clone()).unwrap();
        let values=std::array::from_fn(|i|std::array::from_fn(|j|(i*100+j*7)as u32));
        let next=doc.propose_resources(values).unwrap();
        assert_eq!(doc.state.bytes,raw);
        let before=hpfs::read(&raw).unwrap();
        let after=hpfs::read(&next.bytes).unwrap();
        let kn=key(&doc.state.grid,"kingdominfo");
        for (k,v) in &before.files{
            if k!=&kn{assert_eq!(after.files[k].data,v.data);}
            else{
                for (p,q) in v.data.chunks_exact(152).zip(after.files[k].data.chunks_exact(152)){
                    assert_eq!(&p[..68],&q[..68]);assert_eq!(&p[84..],&q[84..]);
                }
            }
        }
        doc.commit(next);
        for (k,row) in doc.state.mission.kingdoms.iter().zip(values){assert_eq!(k.resources,row);}
        let undo=doc.undo_preview().unwrap().unwrap();
        doc.commit_undo(undo);assert_eq!(doc.state.bytes,raw);
        let redo=doc.redo_preview().unwrap().unwrap();
        doc.commit_redo(redo);
        let mut invalid=values;invalid[7][3]=1_000_000_001;
        let saved=doc.state.bytes.clone();
        assert!(doc.propose_resources(invalid).is_err());assert_eq!(doc.state.bytes,saved);
    }
}

#[cfg(test)]
mod object_stat_tests{
    use super::*;
    #[test]
    fn editor_object_stats_inheritance_and_byte_guard(){
        let mut p=vec![0u8;56];
        put_word(&mut p,0,56);put_word(&mut p,2,1);p[12]=1;p[13]=4;put_word(&mut p,14,9);
        let flags=world::wmp_compat::DEFAULT_STATS;
        p[4..8].copy_from_slice(&flags.to_le_bytes());p[26]=255;
        put_word(&mut p,18,100);put_word(&mut p,20,100);put_word(&mut p,22,10);
        let old=p.clone();let inherited=ObjectStats::read(&p);
        assert_eq!(inherited.hp,0);assert_eq!(inherited.sight,255);
        inherited.patch(&mut p).unwrap();assert_eq!(p,old);
        let custom=ObjectStats{hp:75,max_hp:150,attack:22,defense:5,sight:9,mana:25,max_mana:50};
        custom.patch(&mut p).unwrap();assert_eq!(ObjectStats::read(&p),custom);
        assert_eq!(u32::from_le_bytes(p[4..8].try_into().unwrap()),0);
        for i in 0..56{
            if !(4..8).contains(&i)&&!(18..27).contains(&i)&&!(36..40).contains(&i){assert_eq!(p[i],old[i]);}
        }
        let mut q=p.clone();assert!(ObjectStats{hp:151,..custom}.patch(&mut q).is_err());assert_eq!(q,p);
        inherited.patch(&mut p).unwrap();assert_eq!(ObjectStats::read(&p),inherited);
    }
    #[test]
    fn editor_object_stats_native_roundtrip(){
        let raw=super::super::newmap::create(64,"grass").unwrap();
        let base=Workspace::open(raw).unwrap();
        let a=hpfs::read(&base.state.bytes).unwrap();
        let on=key(&base.state.grid,"objects");let hn=key(&base.state.grid,"header");
        let mut p=vec![0u8;56];put_word(&mut p,0,56);put_word(&mut p,2,class::PEON as u16);
        put_cell(&mut p,[12,12]);p[12]=1;p[13]=1;put_word(&mut p,14,1);put_word(&mut p,18,100);put_word(&mut p,20,100);p[26]=255;
        let (objects,h)=records::encode(&[records::Record{marker:0,code:2<<16,payload:p}],data(&a,&hn).unwrap()).unwrap();
        let initial=base.rewrite(&a,BTreeMap::from([(on.clone(),objects),(hn,h)])).unwrap();
        let mut doc=Workspace::open(initial.bytes.clone()).unwrap();
        let mut stats=doc.object_stats(1).unwrap();stats.hp=80;stats.max_hp=120;stats.attack=15;stats.sight=7;
        let next=doc.propose_object_stats(1,stats).unwrap();
        let before=hpfs::read(&doc.state.bytes).unwrap();let after=hpfs::read(&next.bytes).unwrap();
        for (k,v) in &before.files{if k!=&on{assert_eq!(after.files[k].data,v.data);}}
        doc.commit(next);assert_eq!(doc.object_stats(1).unwrap(),stats);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);
        assert_eq!(doc.state.bytes,initial.bytes);
        let redo=doc.redo_preview().unwrap().unwrap();doc.commit_redo(redo);
        assert_eq!(doc.object_stats(1).unwrap(),stats);
    }
}

#[cfg(test)]
mod group_transaction_tests{
    use super::*;
    fn fixture()->Workspace{
        let base=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let a=hpfs::read(&base.state.bytes).unwrap();
        let on=key(&base.state.grid,"objects");let hn=key(&base.state.grid,"header");
        let records:Vec<_>=(1..=3u16).map(|id|{
            let mut p=vec![0u8;56];put_word(&mut p,0,56);put_word(&mut p,2,class::PEON as u16);
            put_cell(&mut p,[10+id,12]);p[12]=1;p[13]=1;put_word(&mut p,14,id);put_word(&mut p,18,100);put_word(&mut p,20,100);
            records::Record{marker:0,code:2<<16,payload:p}
        }).collect();
        let (o,h)=records::encode(&records,data(&a,&hn).unwrap()).unwrap();
        let next=base.rewrite(&a,BTreeMap::from([(on,o),(hn,h)])).unwrap();
        Workspace::open(next.bytes).unwrap()
    }
    #[test]
    fn editor_inventory_wmp_clipboard_and_save(){
        use super::super::inventory;
        let mut doc=fixture();
        let a=hpfs::read(&doc.state.bytes).unwrap();let on=key(&doc.state.grid,"objects");let hn=key(&doc.state.grid,"header");
        let mut recs=records::decode(data(&a,&on).unwrap(),data(&a,&hn).unwrap()).unwrap();
        let mut p=vec![0u8;0x6a];put_word(&mut p,0,0x6a);put_word(&mut p,2,class::stored_base(class::ITEM_PLUSPLUS)as u16);
        put_cell(&mut p,[11,14]);put_word(&mut p,14,4);p[0x16]=7;p[0x17]=1;put_word(&mut p,0x18,3);
        p[56..62].copy_from_slice(b"sword1");
        recs.push(records::Record{marker:0,code:(6<<16)|(class::ITEM_PLUSPLUS as u32-74),payload:p});
        let (o,h)=records::encode(&recs,data(&a,&hn).unwrap()).unwrap();
        let next=doc.rewrite(&a,BTreeMap::from([(on,o),(hn,h)])).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let a=hpfs::read(&doc.state.bytes).unwrap();
        let k=key(&doc.state.grid,"otinventory");
        let next=doc.rewrite(&a,BTreeMap::from([(k,inventory::encode(&[[1,4]]).unwrap())])).unwrap();
        doc.commit(next);
        assert_eq!(doc.state.mission.initial_inventory,vec![[1,4]]);
        assert!(doc.copy_selection(&[4],&[]).is_err());
        let clip=doc.copy_selection(&[1],&[]).unwrap();assert_eq!(clip.objects.len(),2);
        let (next,ids)=doc.propose_paste_checked(&clip,[20,30],None,|_|[1,1],|_,_,_,_|true).unwrap();
        assert_eq!(ids,vec![5,6]);doc.commit(next);
        assert_eq!(doc.state.mission.initial_inventory,vec![[1,4],[5,6]]);
        let path=std::env::temp_dir().join(format!("ot-inventory-test-{}.wmp",std::process::id()));
        let _=std::fs::remove_file(&path);
        doc.save_as(&path).unwrap();
        let reopened=Workspace::open(std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(reopened.state.mission.initial_inventory,vec![[1,4],[5,6]]);
        std::fs::remove_file(path).unwrap();
        for _ in 0..2{let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);}
        assert_eq!(doc.state.bytes,before);
    }
    #[test]
    fn editor_clipboard_script_ids_and_preservation(){
        use super::super::triggers::{self,Trigger,TriggerWhen,TriggerAction};
        let mut doc=fixture();
        let initial=doc.state.bytes.clone();
        let a=hpfs::read(&doc.state.bytes).unwrap();
        let h=data(&a,&key(&doc.state.grid,"header")).unwrap();
        // Object #4 is not present. It must remain absent even after paste.
        let members=triggers::append(h,&[],&[],&[],&Trigger{when:TriggerWhen::Destroyed(4),action:TriggerAction::Message("Test".into())}).unwrap();
        let next=doc.rewrite_trigger(&a,members).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let clip=doc.copy_selection(&[1,2],&[]).unwrap();
        let check=|_:&MapGrid,m:&MissionWorld,i:usize,cell:[u16;2]|m.objects.iter().enumerate().all(|(j,o)|j==i||[o.x,o.y]!=cell);
        let (next,ids)=doc.propose_paste_checked(&clip,[20,30],None,|_|[1,1],check).unwrap();
        assert_eq!(ids,vec![5,6]);
        assert_eq!(next.mission.script,doc.state.mission.script);
        let a=hpfs::read(&before).unwrap();let b=hpfs::read(&next.bytes).unwrap();
        for suffix in ["events","actions","rules"]{let k=key(&doc.state.grid,suffix);assert_eq!(a.files[&k].data,b.files[&k].data);}
        assert!(!next.mission.objects.iter().any(|o|o.id==4));
        doc.commit(next);let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);assert_eq!(doc.state.bytes,before);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);assert_eq!(doc.state.bytes,initial);
    }
    #[test]
    fn editor_event_edit_dialogue_transaction(){
        use super::super::{conversations::{Line,PhraseEdit},triggers::{Trigger,TriggerWhen,TriggerAction}};
        let mut doc=fixture();
        let lines=[Line{speaker:1,text:"Witaj".into()},Line{speaker:2,text:"Tak".into()},Line{speaker:2,text:"Nie".into()}];
        let next=doc.propose_conversation("ot_talk_1",&lines).unwrap();doc.commit(next);
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:TriggerAction::Conversation("ot_talk_1".into())}).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let next=doc.propose_dialogue_edit("ot_talk_1",1,&PhraseEdit::Links(vec![2,3])).unwrap();doc.commit(next);
        assert_eq!(doc.state.mission.conversations[0].phrases[0].next,vec![2,3]);
        let next=doc.propose_dialogue_edit("ot_talk_1",2,&PhraseEdit::Links(vec![])).unwrap();doc.commit(next);
        let next=doc.propose_dialogue_edit("ot_talk_1",2,&PhraseEdit::Text("Zgadzam się".into())).unwrap();doc.commit(next);
        assert!(doc.propose_dialogue_edit("ot_talk_1",2,&PhraseEdit::Speaker(65535)).is_err());
        for _ in 0..3{let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);}
        assert_eq!(doc.state.bytes,before);
    }
    #[test]
    fn editor_event_dialogue_media_roundtrip(){
        use super::super::{conversations::Line,triggers::{Trigger,TriggerWhen,TriggerAction}};
        let mut doc=fixture();
        let original=doc.state.bytes.clone();
        let lines=[Line{speaker:1,text:"Witaj".into()},Line{speaker:2,text:"Ruszamy".into()}];
        let next=doc.propose_conversation("ot_talk_1",&lines).unwrap();doc.commit(next);
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:TriggerAction::Conversation("ot_talk_1".into())}).unwrap();doc.commit(next);
        // Valid one-track MIDI containing only end-of-track.
        let midi=b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x00\x60MTrk\x00\x00\x00\x04\x00\xff\x2f\x00".to_vec();
        let next=doc.propose_story_asset("mid",midi.clone()).unwrap();doc.commit(next);
        let music=doc.story_assets().unwrap()[2][1].clone();
        let action=TriggerAction::Story{message:"Bitwa".into(),image:String::new(),sound:String::new(),music:music.clone(),seconds:10,close:true};
        let next=doc.propose_append_trigger_action("ot_rule_1",&action).unwrap();doc.commit(next);
        assert_eq!(doc.state.mission.conversations[0].phrases.len(),2);
        let a=hpfs::read(&doc.state.bytes).unwrap();assert_eq!(a.files[music.as_bytes()].data,midi);
        assert_eq!(doc.state.mission.script.rules[0].actions.len(),2);
        for _ in 0..4{let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);}
        assert_eq!(doc.state.bytes,original);
    }
    #[test]
    fn editor_hero_import_and_copy(){
        let mut doc=fixture();
        // RGB555 BMP, 48x48, no compression, DWORD-aligned scanlines.
        let mut bmp=vec![0u8;54+48*48*2];
        bmp[..2].copy_from_slice(b"BM");let len=bmp.len()as u32;
        bmp[2..6].copy_from_slice(&len.to_le_bytes());bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
        bmp[14..18].copy_from_slice(&40u32.to_le_bytes());bmp[18..22].copy_from_slice(&48i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&48i32.to_le_bytes());bmp[26..28].copy_from_slice(&1u16.to_le_bytes());bmp[28..30].copy_from_slice(&16u16.to_le_bytes());
        bmp[34..38].copy_from_slice(&(48u32*48*2).to_le_bytes());
        let next=doc.propose_import_portrait(1,48,bmp.clone()).unwrap();doc.commit(next);
        let mut value=doc.object_identity(1).unwrap();value.name="Weles".into();
        let next=doc.propose_identity(1,&value).unwrap();doc.commit(next);
        let next=doc.propose_unit_level(1,12).unwrap();doc.commit(next);
        assert!(doc.portrait_choices(48).unwrap().contains(&value.portrait));
        let clip=doc.copy_selection(&[1,2],&[]).unwrap();
        let (next,ids)=doc.propose_paste_checked(&clip,[20,30],None,|_|[1,1],|_,_,_,_|true).unwrap();
        assert_eq!(ids,vec![4,5]);doc.commit(next);
        assert_eq!(doc.object_identity(4).unwrap(),value);assert_eq!(doc.unit_level(4).unwrap(),12);
        let path=std::env::temp_dir().join(format!("ot-hero-test-{}.wmp",std::process::id()));
        let _=std::fs::remove_file(&path);
        doc.save_as(&path).unwrap();
        let reopened=Workspace::open(std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(reopened.object_identity(4).unwrap(),value);
        assert_eq!(reopened.unit_level(4).unwrap(),12);
        assert!(reopened.portrait_choices(48).unwrap().contains(&value.portrait));
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn editor_hero_campaign_carry_roundtrip(){
        let mut doc=fixture();
        assert!(doc.propose_campaign_carry(1,true).is_err());
        let identity=super::super::hero::Identity{name:"Weles".into(),..Default::default()};
        let next=doc.propose_identity(1,&identity).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let next=doc.propose_campaign_carry(1,true).unwrap();doc.commit(next);
        assert!(doc.campaign_carry(1).unwrap());
        assert_eq!(doc.object_identity(1).unwrap(),identity);
        let next=doc.propose_campaign_carry(1,false).unwrap();doc.commit(next);
        assert!(!doc.campaign_carry(1).unwrap());
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);
        assert!(doc.campaign_carry(1).unwrap());
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);assert_eq!(doc.state.bytes,before);
    }
    #[test]
    fn editor_hero_identity_level_roundtrip(){
        let mut doc=fixture();
        let original=doc.state.bytes.clone();
        let next=doc.propose_unit_level(1,12).unwrap();doc.commit(next);
        assert_eq!(doc.unit_level(1).unwrap(),12);
        let value=super::super::hero::Identity{name:"Weles".into(),subtitle:"Strażnik".into(),..Default::default()};
        let next=doc.propose_identity(1,&value).unwrap();doc.commit(next);
        assert_eq!(doc.object_identity(1).unwrap(),value);
        assert_eq!(doc.unit_level(1).unwrap(),12);
        assert_eq!(doc.object_identity(2).unwrap(),Default::default());
        let next=doc.propose_unit_level(1,18).unwrap();doc.commit(next);
        assert_eq!(doc.object_identity(1).unwrap(),value);
        assert_eq!(doc.unit_level(1).unwrap(),18);
        for _ in 0..3{let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);}
        assert_eq!(doc.state.bytes,original);
    }
    #[test]
    fn editor_clipboard_group_snapshot_roundtrip(){
        let mut doc=fixture();
        let stats=ObjectStats{hp:80,max_hp:150,attack:22,defense:5,sight:9,mana:25,max_mana:50};
        let next=doc.propose_object_stats(1,stats).unwrap();doc.commit(next);
        let a=hpfs::read(&doc.state.bytes).unwrap();let mut grid=doc.state.grid.clone();
        super::super::paint::tree(&mut grid,[14,15],7).unwrap();
        let tn=key(&grid,"tiles");
        let next=doc.rewrite(&a,BTreeMap::from([(tn,grid.cells.iter().flat_map(|v|v.to_le_bytes()).collect())])).unwrap();doc.commit(next);
        let original=doc.state.bytes.clone();
        let clip=doc.copy_selection(&[1,2,3],&[[14,15]]).unwrap();
        assert_eq!(clip.anchor,[11,12]);assert_eq!(clip.len(),4);
        let check=|_:&MapGrid,m:&MissionWorld,i:usize,cell:[u16;2]|m.objects.iter().enumerate().all(|(j,o)|j==i||[o.x,o.y]!=cell);
        assert!(doc.propose_paste_checked(&clip,[11,12],None,|_|[1,1],check).is_err());
        assert!(doc.propose_paste_checked(&clip,[63,63],None,|_|[1,1],check).is_err());
        assert_eq!(doc.state.bytes,original);
        let (next,ids)=doc.propose_paste_checked(&clip,[20,30],None,|_|[1,1],check).unwrap();
        assert_eq!(ids,vec![4,5,6]);
        for (i,o) in next.mission.objects[3..].iter().enumerate(){
            let source=&doc.state.mission.objects[i];let mut payload=source.data.clone();
            put_word(&mut payload,14,ids[i]);put_cell(&mut payload,[20+i as u16,30]);
            assert_eq!(o.data,payload);
        }
        assert_eq!(next.grid.cells[33*64+23]>>11,7);
        assert_eq!(next.grid.cells[15*64+14]>>11,7);
        doc.commit(next);assert_eq!(doc.object_stats(4).unwrap(),stats);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);assert_eq!(doc.state.bytes,original);
        let redo=doc.redo_preview().unwrap().unwrap();doc.commit_redo(redo);
        let (next,ids)=doc.propose_paste_checked(&clip,[35,35],None,|_|[1,1],check).unwrap();
        assert_eq!(ids,vec![7,8,9]);doc.commit(next);
        assert_eq!(doc.object_stats(7).unwrap(),stats);
        assert!(doc.copy_selection(&[1,1],&[]).is_err());assert!(doc.copy_selection(&[],&[[0,0]]).is_err());
        assert_eq!(doc.copy_selection(&[],&[[14,15]]).unwrap().len(),1);
    }
    #[test]
    fn editor_group_transaction_final_positions_and_undo(){
        let mut doc=fixture();let original=doc.state.bytes.clone();
        let check=|_:&MapGrid,m:&MissionWorld,i:usize,cell:[u16;2]|m.objects.iter().enumerate().all(|(j,o)|j==i||[o.x,o.y]!=cell);
        assert!(doc.propose_group_checked(&[1,2],Some([1,0]),check).is_err());
        assert_eq!(doc.state.bytes,original);
        let next=doc.propose_group_checked(&[1,2,3],Some([1,0]),check).unwrap();
        assert_eq!(next.mission.objects.iter().map(|o|o.x).collect::<Vec<_>>(),vec![12,13,14]);
        assert!(doc.propose_group_checked(&[1,1],Some([1,0]),check).is_err());
        assert!(doc.propose_group_checked(&[1,2],Some([-100,0]),check).is_err());
        doc.commit(next);let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);
        assert_eq!(doc.state.bytes,original);
        let redo=doc.redo_preview().unwrap().unwrap();doc.commit_redo(redo);
        let next=doc.propose_group_checked(&[1,3],None,check).unwrap();
        assert_eq!(next.mission.objects.len(),1);assert_eq!(next.mission.objects[0].id,2);
        doc.commit(next);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);
        assert_eq!(doc.state.mission.objects.len(),3);
    }
}

#[cfg(test)]
mod scenario_editor_tests{
    use super::*;
    #[test]
    fn editor_scenario_initial_diplomacy_roundtrip(){
        let mut w=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let original=w.state.bytes.clone();
        let value=InitialDiplomacy{from:1,to:2,relation:DiplomaticRelation::Ally,sharing:7,mutual:true,shared_victory:true};
        let next=w.propose_initial_diplomacy(value).unwrap();w.commit(next);
        let matrix=w.initial_diplomacy().unwrap();
        assert_eq!(matrix[1]&0x77,0x47);assert_eq!(matrix[8]&0x77,0x47);assert_eq!(matrix[0]&8,8);
        let neutral=InitialDiplomacy{relation:DiplomaticRelation::Neutral,sharing:0,mutual:false,..value};
        let next=w.propose_initial_diplomacy(neutral).unwrap();w.commit(next);
        assert_eq!(w.initial_diplomacy().unwrap()[1]&0x77,0x20);
        assert_eq!(w.initial_diplomacy().unwrap()[8]&0x77,0x47);
        assert!(w.propose_initial_diplomacy(InitialDiplomacy{to:1,..value}).is_err());
        assert!(w.propose_initial_diplomacy(InitialDiplomacy{to:3,..value}).is_err());
        let next=w.undo_preview().unwrap().unwrap();w.commit_undo(next);
        let next=w.undo_preview().unwrap().unwrap();w.commit_undo(next);
        assert_eq!(w.state.bytes,original);
    }
    #[test]
    fn editor_scenario_settings_and_scripts_roundtrip(){
        let original=include_bytes!("fixtures/legacy-scenario-v0.wmp").to_vec();
        let mut doc=Workspace::open(original.clone()).unwrap();
        let old=doc.scenario_settings().unwrap();
        let settings=ScenarioSettings{no_fog:!old.no_fog,explored:!old.explored,population:300};
        let report=doc.scenario_report().unwrap();
        assert!(report.contains("1 zdarzeń, 1 akcji, 1 reguł"));
        let next=doc.propose_scenario_settings(settings).unwrap();
        let a=hpfs::read(&original).unwrap();let b=hpfs::read(&next.bytes).unwrap();
        let hn=key(&doc.state.grid,"header");
        for (k,m) in &a.files{
            if k!=&hn{assert_eq!(m.data,b.files[k].data);}
            else{
                for (i,(x,y)) in m.data.iter().zip(&b.files[k].data).enumerate(){
                    if ![0x4e,0x4f,0x128,0x129].contains(&i){assert_eq!(x,y);}
                }
            }
        }
        doc.commit(next);assert_eq!(doc.scenario_settings().unwrap(),settings);
        assert_eq!(doc.scenario_report().unwrap(),report);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);assert_eq!(doc.state.bytes,original);
        let redo=doc.redo_preview().unwrap().unwrap();doc.commit_redo(redo);
        assert_eq!(doc.scenario_settings().unwrap(),settings);
        assert!(doc.propose_scenario_settings(ScenarioSettings{population:0,..settings}).is_err());
    }
    #[test]
    fn editor_scenario_legacy_header_noop(){
        let mut h=vec![0;0x132];h[0x4e]=7;h[0x4f]=2;put_word(&mut h,0x128,200);
        let old=h.clone();ScenarioSettings::read(&h).unwrap().patch(&mut h).unwrap();assert_eq!(h,old);
    }
}

#[cfg(test)]
mod trigger_workspace_tests{
    use super::*;
    use super::super::triggers::{Trigger,TriggerWhen,TriggerAction};
    #[test]
    fn editor_trigger_edit_spawn_workspace(){
        let mut doc=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let old=TriggerAction::Spawn{class:class::PEON as u16,count:5,owner:1,nation:1,rect:[10,10,20,20]};
        let new=TriggerAction::Spawn{class:class::PEON as u16,count:15,owner:1,nation:1,rect:[15,15,30,30]};
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::After(5),action:old.clone()}).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let next=doc.propose_trigger_spawn("ot_rule_1",&new).unwrap();doc.commit(next);
        let after=doc.state.bytes.clone();
        let reopened=Workspace::open(after.clone()).unwrap();
        assert_eq!(reopened.editable_trigger_spawns().unwrap(),vec![("ot_rule_1".into(),new)]);
        let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);assert_eq!(doc.state.bytes,before);
        let next=doc.redo_preview().unwrap().unwrap();doc.commit_redo(next);assert_eq!(doc.state.bytes,after);
    }
    #[test]
    fn editor_trigger_spawn_workspace(){
        let mut doc=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let original=doc.state.bytes.clone();
        let action=TriggerAction::Spawn{class:class::PEON as u16,count:5,owner:1,nation:1,rect:[10,10,20,20]};
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::After(5),action:action.clone()}).unwrap();
        doc.commit(next);
        let reopened=Workspace::open(doc.state.bytes.clone()).unwrap();
        assert_eq!(reopened.state.mission.script,doc.state.mission.script);
        assert!(matches!(&reopened.state.mission.script.actions[1].value,crate::script::Action::Spawn{civilization:1,..}));
        for (owner,rect) in [(0,[10,10,20,20]),(1,[10,10,64,20])]{
            let bad=TriggerAction::Spawn{class:class::PEON as u16,count:5,owner,nation:1,rect};
            assert!(doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:bad}).is_err());
        }
        let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);assert_eq!(doc.state.bytes,original);
    }
    #[test]
    fn editor_trigger_edit_timer_workspace(){
        let mut doc=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::After(60),action:TriggerAction::Win(1)}).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let next=doc.propose_trigger_timer("ot_rule_1",5).unwrap();doc.commit(next);
        let after=doc.state.bytes.clone();
        let reopened=Workspace::open(after.clone()).unwrap();
        assert_eq!(reopened.editable_trigger_timers().unwrap(),vec![("ot_rule_1".into(),5)]);
        let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);assert_eq!(doc.state.bytes,before);
        let next=doc.redo_preview().unwrap().unwrap();doc.commit_redo(next);assert_eq!(doc.state.bytes,after);
    }
    #[test]
    fn editor_trigger_timed_workspace(){
        let mut doc=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::After(60),action:TriggerAction::Win(1)}).unwrap();doc.commit(next);
        let saved=doc.state.bytes.clone();
        let mut reopened=Workspace::open(saved.clone()).unwrap();
        assert_eq!(reopened.state.mission.script.actions[0].value,crate::script::Action::Delay("60000".into()));
        let next=reopened.propose_remove_trigger("ot_rule_1").unwrap();reopened.commit(next);
        assert!(reopened.state.mission.script.actions.is_empty());
        let prev=reopened.undo_preview().unwrap().unwrap();reopened.commit_undo(prev);assert_eq!(reopened.state.bytes,saved);
    }
    #[test]
    fn editor_trigger_remove_reopen_and_undo(){
        let mut doc=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())}).unwrap();doc.commit(next);
        let before=doc.state.bytes.clone();
        let mut doc=Workspace::open(before.clone()).unwrap();
        let next=doc.propose_remove_trigger("ot_rule_1").unwrap();doc.commit(next);
        assert!(doc.state.mission.script.rules.is_empty());
        let reopened=Workspace::open(doc.state.bytes.clone()).unwrap();
        assert!(reopened.removable_triggers().unwrap().is_empty());
        let archive=hpfs::read(&reopened.state.bytes).unwrap();
        assert!(no_scripts(&reopened.state,&archive).is_ok());
        let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);assert_eq!(doc.state.bytes,before);
        let next=doc.redo_preview().unwrap().unwrap();doc.commit_redo(next);
        assert!(doc.state.mission.script.rules.is_empty());
    }
    #[test]
    fn editor_trigger_edit_message_reopen(){
        let mut doc=Workspace::open(super::super::newmap::create(64,"grass").unwrap()).unwrap();
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())}).unwrap();
        doc.commit(next);
        let before=doc.state.bytes.clone();
        let mut doc=Workspace::open(before.clone()).unwrap();
        let next=doc.propose_trigger_message("ot_action_1","Nowy tekst").unwrap();doc.commit(next);
        let reopened=Workspace::open(doc.state.bytes.clone()).unwrap();
        assert_eq!(reopened.editable_trigger_messages().unwrap()[0].1,"Nowy tekst");
        let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);
        assert_eq!(doc.state.bytes,before);
        let redo=doc.redo_preview().unwrap().unwrap();doc.commit_redo(redo);
        assert_eq!(doc.editable_trigger_messages().unwrap()[0].1,"Nowy tekst");
    }
    #[test]
    fn editor_trigger_workspace_roundtrip_and_undo(){
        let original=super::super::newmap::create(64,"grass").unwrap();
        let mut doc=Workspace::open(original.clone()).unwrap();
        let trigger=Trigger{when:TriggerWhen::Start,action:TriggerAction::Message("Witaj".into())};
        let next=doc.propose_trigger(&trigger).unwrap();
        doc.commit(next);
        assert_eq!(doc.state.mission.script.rules.len(),1);
        assert_eq!(doc.state.mission.script.events.len(),0);
        let first=doc.state.bytes.clone();
        let old=doc.scenario_settings().unwrap();
        let next=doc.propose_scenario_settings(ScenarioSettings{no_fog:!old.no_fog,..old}).unwrap();
        doc.commit(next);
        assert_eq!(doc.state.mission.script.rules.len(),1);
        let next=doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:TriggerAction::Win(1)}).unwrap();
        doc.commit(next);
        assert_eq!(doc.state.mission.script.rules.len(),2);
        assert!(doc.propose_trigger(&Trigger{when:TriggerWhen::Destroyed(123),action:TriggerAction::Lose(1)}).is_err());
        assert!(doc.propose_trigger(&Trigger{when:TriggerWhen::Start,action:TriggerAction::Win(8)}).is_err());
        for _ in 0..2{let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);}
        assert_eq!(doc.state.bytes,first);
        let prev=doc.undo_preview().unwrap().unwrap();doc.commit_undo(prev);assert_eq!(doc.state.bytes,original);
        let redo=doc.redo_preview().unwrap().unwrap();doc.commit_redo(redo);assert_eq!(doc.state.bytes,first);
    }
}
