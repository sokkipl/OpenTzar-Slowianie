"""Atomic group property changes, preserving native map record identities."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
def once(s,a,b):
    assert s.count(a)==1,f"Group anchor {a[:90]!r}: {s.count(a)}"
    return s.replace(a,b,1)
p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"pub struct Proposal{ pub state:State, pub selected:Option<u16> }",'''#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct GroupProperties{
    pub owner:Option<u8>,pub hp:Option<u16>,pub max_hp:Option<u16>,
    pub attack:Option<u16>,pub defense:Option<u16>,pub level:Option<u16>,
}
pub struct Proposal{ pub state:State, pub selected:Option<u16> }''')
s=once(s,"    pub fn propose_object_stats(&self,id:u16,stats:ObjectStats)->crate::Result<State>{",'''    pub fn propose_group_properties(&self,ids:&[u16],change:GroupProperties)->crate::Result<State>{
        if ids.is_empty()||ids.len()>512{return Err("Wybierz 1–512 obiektów".into());}
        let s=&self.state;let archive=hpfs::read(&s.bytes)?;no_scripts(s,&archive)?;
        if let Some(owner)=change.owner{
            if !(1..=8).contains(&owner)||!s.mission.kingdoms.get(owner as usize-1).is_some_and(|k|k.active){
                return Err("Wybierz aktywnego gracza".into());
            }
        }
        let on=key(&s.grid,"objects");let hn=key(&s.grid,"header");
        let header=data(&archive,&hn)?;
        let mut recs=records::decode(data(&archive,&on)?,header)?;
        let mut expected=s.mission.objects.clone();
        let mut seen=std::collections::BTreeSet::new();
        for &id in ids{
            let i=object_pos(s,id)?;
            if !seen.insert(i){return Err("Powtórzony obiekt w grupie".into());}
            let o=&s.mission.objects[i];let r=recs.get_mut(i).ok_or("Brak rekordu")?;
            if !o.selectable()||!templates::supported_layout(o.class)||
                r.id()?!=id||r.class()?!=o.class||r.payload!=o.data||r.payload.len()!=56||
                r.payload[0..2]!=56u16.to_le_bytes()||o.flags&!world::wmp_compat::DEFAULT_STATS!=0||
                o.mole!=0||o.control!=[0;8]||o.sight!=[0;8]{
                return Err(format!("Nieobsługiwany rekord #{id}; nic nie zmieniono").into());
            }
            if change.owner.is_some()&&(!(1..=8).contains(&o.owner)||
                s.mission.initial_inventory.iter().any(|pair|pair.contains(&id))){
                return Err("Zmiana właściciela neutralnego obiektu lub obiektu z przypisanym wyposażeniem wymaga osobnej edycji".into());
            }
            let mut stats=ObjectStats::read(&r.payload);
            if let Some(v)=change.hp{stats.hp=v;}
            if let Some(v)=change.max_hp{stats.max_hp=v;}
            if let Some(v)=change.attack{stats.attack=v;}
            if let Some(v)=change.defense{stats.defense=v;}
            stats.patch(&mut r.payload)?;
            if let Some(v)=change.level{
                if !class::is_unit(o.class){return Err("Poziom można zmienić tylko grupie jednostek".into());}
                put_word(&mut r.payload,28,v);
            }
            if let Some(owner)=change.owner{r.payload[12]=owner;}
            let out=&mut expected[i];
            out.data=r.payload.clone();
            out.owner=if r.payload[12]==255{0}else{r.payload[12]};
            out.flags=u32::from_le_bytes(r.payload[4..8].try_into().unwrap());
            out.health=u16::from_le_bytes(r.payload[18..20].try_into().unwrap());
            out.max_health=u16::from_le_bytes(r.payload[20..22].try_into().unwrap());
        }
        let (objects,h)=records::encode(&recs,header)?;
        if h!=header{return Err("Naruszono nagłówek".into());}
        let next=self.rewrite(&archive,BTreeMap::from([(on.clone(),objects.clone())]))?;
        let check=hpfs::read(&next.bytes)?;
        if data(&check,&on)?!=objects.as_slice()||next.grid.cells!=s.grid.cells||next.grid.side!=s.grid.side||
            next.biome!=s.biome||next.mission.script!=s.mission.script||
            next.mission.objects.len()!=expected.len()||
            next.mission.objects.iter().zip(&expected).any(|(a,b)|!same_object(a,b))||
            archive.files.iter().any(|(k,m)|k!=&on&&check.files.get(k).map(|v|&v.data)!=Some(&m.data)){
            return Err("Silnik nie potwierdził edycji grupowej".into());
        }
        Ok(next)
    }
    pub fn propose_object_stats(&self,id:u16,stats:ObjectStats)->crate::Result<State>{''')
s=once(s,"    fn editor_group_transaction_final_positions_and_undo(){",'''    fn editor_group_properties_atomic_undo(){
        let mut doc=fixture();let original=doc.state.bytes.clone();
        let change=GroupProperties{hp:Some(70),max_hp:Some(120),attack:Some(15),level:Some(3),..Default::default()};
        assert!(doc.propose_group_properties(&[1,99],change).is_err());
        assert_eq!(doc.state.bytes,original);
        let next=doc.propose_group_properties(&[1,2],change).unwrap();
        assert_eq!(next.mission.objects[0].health,70);
        assert_eq!(next.mission.objects[1].word(28),3);
        assert!(same_object(&doc.state.mission.objects[2],&next.mission.objects[2]));
        doc.commit(next);
        assert_eq!(doc.object_stats(1).unwrap().attack,15);
        let undo=doc.undo_preview().unwrap().unwrap();doc.commit_undo(undo);
        assert_eq!(doc.state.bytes,original);
        assert!(doc.propose_group_properties(&[1,2],GroupProperties{hp:Some(200),max_hp:Some(100),..Default::default()}).is_err());
        assert_eq!(doc.state.bytes,original);
    }
    #[test]
    fn editor_group_transaction_final_positions_and_undo(){''')
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor/native_dialog.rs"
s=p.read_text(encoding="utf-8")
s+= '''
pub fn group_properties(owner:isize,count:usize,players:&[(u8,String)])->Dialog<retzar::world::editor_catalog::workspace::GroupProperties>{
    use retzar::world::editor_catalog::workspace::GroupProperties;
    let mut f=Form{title:format!("Właściwości grupy ({count})"),w:310,h:179,controls:vec![]};
    f.label([8,8,294,16],"Puste pole = bez zmian; 0 = domyślne statystyki.");
    let mut names=vec!["Bez zmian".to_owned()];
    names.extend(players.iter().map(|(id,name)|format!("Gracz {id}: {name}")));
    f.label([8,32,115,10],"Właściciel (nacja bez zmian)");
    f.add(7600,[145,30,155,90],"",Kind::Combo(names,0));
    for (i,label) in ["HP","Maks. HP","Atak","Obrona","Poziom jednostki"].into_iter().enumerate(){
        let y=50+18*i as i16;
        f.label([8,y+2,130,10],label);
        f.add(7601+i as u16,[145,y,155,13],"",Kind::Bounded(65536,65536));
    }
    f.buttons([192,157,50,14],[250,157,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if v.len()==6=>{
            let value=|i:usize|u16::try_from(v[i]).ok();
            let player=if v[0]==0{None}else{players.get(v[0]as usize-1).map(|p|p.0)};
            if v[0]!=0&&player.is_none(){return Dialog::Unavailable;}
            Dialog::Accepted(GroupProperties{owner:player,hp:value(1),max_hp:value(2),attack:value(3),defense:value(4),level:value(5)})
        }
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
'''
s=once(s,'wide(&n.to_string()).as_ptr()','wide(&if *n==65536&&(7601..=7605).contains(&c.id){String::new()}else{n.to_string()}).as_ptr()')
s=once(s,'String::from_utf16_lossy(&buf[..n]).parse::<u32>().ok().filter(|n|*n<=max)','if n==0&&max==65536&&(7601..=7605).contains(&c.id){Some(65536)}else{String::from_utf16_lossy(&buf[..n]).parse::<u32>().ok().filter(|n|*n<=max)}')
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'            if e.group.len()>1{e.status="Wybierz jeden obiekt, aby edytować jego właściwości".into();e.ui_dirty=true;return;}','''            if e.group.len()>1{
                let owner=file_dialog::owner(w);
                let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active)
                    .map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
                match native_dialog::group_properties(owner,e.group.len(),&players){
                    native_dialog::Dialog::Accepted(change) if change!=Default::default()=>{
                        let result=(||->Result<_>{
                            let next=e.edit.propose_group_properties(&e.group,change)?;
                            let rendered=prepare(&e.assets,&next,&e.stem)?;
                            Ok((next,rendered))
                        })();
                        match result{
                            Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status=format!("Zmieniono właściwości {} obiektów.",e.group.len());}
                            Err(err)=>{e.status=format!("Odrzucono zmiany grupy: {err}");file_dialog::error(owner,&e.status);}
                        }
                    }
                    native_dialog::Dialog::Unavailable=>e.status="Okno właściwości grupy niedostępne".into(),
                    _=>{}
                }
                w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
                e.ui_dirty=true;return;
            }''')
# Explicit group move tool: right click remains cancel, never moves anything.
s=once(s,"    FocusSearch,ClearSearch,SearchPick(Brush,u8),Open,","    MoveGroup,FocusSearch,ClearSearch,SearchPick(Brush,u8),Open,")
s=once(s,"    search_query:String,search_focus:bool,","    group_move:bool,\n    search_query:String,search_focus:bool,")
s=once(s,"        search_query:String::new(),search_focus:false,","        group_move:false,\n        search_query:String::new(),search_focus:false,")
s=once(s,'("Powiel\\tCtrl+D",Action::DuplicateSelection),','("Powiel\\tCtrl+D",Action::DuplicateSelection),("Przesuń grupę",Action::MoveGroup),')
s=once(s,"    let before=e.layout();\n    e.marquee=None;","    let before=e.layout();\n    if !matches!(a,Action::MoveGroup|Action::Scroll(_)){e.group_move=false;}\n    e.marquee=None;")
s=once(s,"        Action::FocusSearch=>","""        Action::MoveGroup=>{
            if e.group.len()>1&&e.selected.is_some(){
                e.group_move=true;e.brush=Brush::Select;e.pan_mode=false;e.drag=None;
                e.status="LPM: nowa pozycja grupy, PPM: anuluj".into();
            }else{e.status="Zaznacz grupę obiektów".into();}
        }
        Action::FocusSearch=>""")
s=once(s,"fn cancel_map_selection(w:&mut World,e:&mut Editor){","fn cancel_map_selection(w:&mut World,e:&mut Editor){\n    e.group_move=false;")
s=once(s,"    if left&&e.brush==Brush::Paste{apply_paste(w,e,cell);return;}","""    if left&&e.group_move{
        e.group_move=false;
        if let Some(o)=e.edit.state.mission.objects.iter().find(|o|Some(o.id)==e.selected){
            let delta=[cell[0]as i32-o.x as i32,cell[1]as i32-o.y as i32];
            if delta!=[0,0]{apply_group(w,e,Some(delta));}
        }
        return;
    }
    if left&&e.brush==Brush::Paste{apply_paste(w,e,cell);return;}""")
s=once(s,"                    if e.brush==Brush::Select&&(alt||ctrl){","                    if e.group_move{click_map(w,e,p,size,true,false);}\n                    else if e.brush==Brush::Select&&(alt||ctrl){")
p.write_text(s,encoding="utf-8")
print("Atomic group edit overlay applied")
