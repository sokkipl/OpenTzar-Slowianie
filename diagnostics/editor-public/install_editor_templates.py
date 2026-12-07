"""Portable editor templates, based on the verified native WMP clipboard."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/"src"
def once(s,a,b):
    assert s.count(a)==1,f"Template anchor {a[:110]!r}: {s.count(a)}"
    return s.replace(a,b,1)
p=root/"world/editor_catalog/hpfs.rs"
s=p.read_text(encoding="utf-8")
s=once(s,'if name != super::super::wmp_compat::MEMBER && !editor_asset_member(&key) { return Err("invalid extension name"); }','if name != super::super::wmp_compat::MEMBER && !editor_asset_member(&key) && !(name=="opentzar.template"&&bytes.as_slice()==b"OTPL1") { return Err("invalid extension name"); }')
p.write_text(s,encoding="utf-8")
p=root/"world/editor_catalog/workspace.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"pub const MAX_CLIPBOARD_ITEMS:usize=4096;",'''pub const MAX_CLIPBOARD_ITEMS:usize=4096;
const TEMPLATE_MEMBER:&str="opentzar.template";
const TEMPLATE_VERSION:&[u8]=b"OTPL1";
const TEMPLATE_MAX_BYTES:usize=16*1024*1024;''')
s=once(s,"    pub fn is_empty(&self)->bool{self.len()==0}\n}",'''    pub fn is_empty(&self)->bool{self.len()==0}
    /// Remap only player-owned objects. Neutral animals/items remain neutral.
    pub fn set_template_owner(&mut self,owner:u8)->crate::Result<()>{
        if !(1..=8).contains(&owner){return Err("Nieprawidłowy właściciel".into());}
        for (o,r) in self.objects.iter_mut().zip(&mut self.records){
            if (1..=8).contains(&o.owner){o.owner=owner;o.data[12]=owner;r.payload[12]=owner;}
        }
        Ok(())
    }
    /// Rotate the layout, not the original fixed-perspective building art.
    /// Directional geometry is intentionally not guessed.
    pub fn rotate_template(&mut self,turns:u8)->crate::Result<()>{
        if turns>3{return Err("Nieprawidłowy obrót szablonu".into());}
        if turns==0{return Ok(());}
        if self.objects.iter().any(|o|matches!(o.class,class::GATE_STONE|class::GATE_WOOD|class::BRIDGE)){
            return Err("Szablon z bramą lub mostem: użyj oryginalnego kierunku".into());
        }
        let mut next=self.clone();
        for _ in 0..turns{
            let max_y=next.objects.iter().map(|o|o.y).chain(next.trees.iter().map(|(p,_)|p[1])).max().ok_or("Pusty szablon")?;
            let a=next.anchor;
            let turn=|p:[u16;2]|->[u16;2]{[max_y-p[1],p[0]-a[0]]};
            for (o,r) in next.objects.iter_mut().zip(&mut next.records){
                let cell=turn([o.x,o.y]);o.x=cell[0];o.y=cell[1];
                put_cell(&mut o.data,cell);put_cell(&mut r.payload,cell);
                if o.class==class::GROUND_OBJECT&&r.payload.len()==116{
                    for p in [&mut o.data,&mut r.payload]{put_word(p,102,cell[0]*32);put_word(p,104,cell[1]*32);}
                }
                if class::is_unit(o.class)&&o.variant&0x8000!=0{
                    o.variant=(o.variant&!7)|((o.variant+2)&7);
                    put_word(&mut o.data,16,o.variant);put_word(&mut r.payload,16,o.variant);
                }
            }
            for (p,_) in &mut next.trees{*p=turn(*p);}
            next.anchor=[0,0];
        }
        *self=next;Ok(())
    }
    pub fn template_preview(&self,to:[u16;2],side:usize,lib:&ObjectLibrary)->Vec<([u16;2],[usize;2])>{
        self.objects.iter().filter_map(|o|{
            let cell=shifted_cell([o.x,o.y],self.anchor,to,side).ok()?;
            let size=if o.building()||matches!(o.class,class::RES_GOLD|class::RES_STONE){lib.cell_footprint(o)}
                else if o.class==class::FISHPATCH{[2,2]}else if class::is_unit(o.class){world::unit_cells(o.class)}else{[1,1]};
            Some((cell,size))
        }).chain(self.trees.iter().filter_map(|(p,_)|Some((shifted_cell(*p,self.anchor,to,side).ok()?,[1,1])))).collect()
    }
}''')
s=once(s,"    /// Same in-memory placement validator for preview and committed paste.",'''    /// Store only selected objects, trees and linked inventory, not the source
    /// map, scenario scripts, terrain or player settings. The embedded WMP
    /// supplies native record validation and the required-mod manifest.
    pub fn save_template(&self,clip:&Clipboard,path:&Path)->crate::Result<()>{
        if !path.extension().is_some_and(|s|s.eq_ignore_ascii_case("otpl"))||clip.is_empty()||clip.len()>MAX_CLIPBOARD_ITEMS||clip.records.len()!=clip.objects.len(){
            return Err("Nieprawidłowy szablon".into());
        }
        if clip.objects.iter().any(|o|super::hero::Identity::from_object(o)!=Default::default()){
            return Err("Szablon V1: opisane postacie i własne portrety pozostają w zwykłym schowku".into());
        }
        let base=Workspace::open(super::newmap::create(self.state.grid.side,&self.state.biome)?)?;
        let a=hpfs::read(&base.state.bytes)?;
        let on=key(&base.state.grid,"objects");let hn=key(&base.state.grid,"header");
        let tn=key(&base.state.grid,"tiles");
        let (objects,header)=records::encode(&clip.records,data(&a,&hn)?)?;
        let mut grid=base.state.grid.clone();
        for &(cell,image) in &clip.trees{super::paint::tree(&mut grid,cell,image)?;}
        let mut changes=BTreeMap::from([(on,objects),(hn,header),(tn,grid.cells.iter().flat_map(|v|v.to_le_bytes()).collect())]);
        if !clip.inventory.is_empty(){changes.insert(key(&base.state.grid,"otinventory"),super::inventory::encode(&clip.inventory)?);}
        let next=base.rewrite(&a,changes)?;
        if next.mission.objects.len()!=clip.objects.len()||next.mission.objects.iter().zip(&clip.objects).any(|(a,b)|!same_object(a,b)){
            return Err("Szablon różni się od natywnych rekordów".into());
        }
        let raw=hpfs::set_root_member(&next.bytes,TEMPLATE_MEMBER,TEMPLATE_VERSION.to_vec())?;
        let fragment=Workspace::open(raw)?;
        fragment.save_as(path)
    }
    pub fn load_template(path:&Path,target_biome:&str)->crate::Result<Clipboard>{
        if !path.extension().is_some_and(|s|s.eq_ignore_ascii_case("otpl"))||
            std::fs::metadata(path)?.len()>TEMPLATE_MAX_BYTES as u64{return Err("Wymagany szablon .otpl do 16 MB".into());}
        let bytes=std::fs::read(path)?;
        if bytes.len()>TEMPLATE_MAX_BYTES{return Err("Szablon za duży".into());}
        let container=Container::from_bytes(bytes.clone())?;
        if container.get(TEMPLATE_MEMBER)?!=TEMPLATE_VERSION{return Err("Nieobsługiwana wersja szablonu".into());}
        let fragment=Workspace::open(bytes)?;
        let ids=fragment.state.mission.objects.iter().map(|o|o.id).collect::<Vec<_>>();
        let grid=&fragment.state.grid;
        let trees=grid.cells.iter().enumerate().filter(|(_,v)|**v>>11!=0)
            .map(|(i,_)|[(i%grid.side)as u16,(i/grid.side)as u16]).collect::<Vec<_>>();
        if !trees.is_empty()&&fragment.state.biome!=target_biome{return Err("Szablon drzew wymaga tego samego zestawu terenu".into());}
        if !fragment.state.mission.script.events.is_empty()||!fragment.state.mission.script.actions.is_empty()||
            !fragment.state.mission.script.rules.is_empty()||fragment.state.mission.campaign||
            !fragment.state.mission.sounds.is_empty()||!fragment.state.mission.conversations.is_empty(){
            return Err("Szablon nie może zawierać skryptów ani rozmów".into());
        }
        fragment.copy_selection(&ids,&trees)
    }
    /// Same in-memory placement validator for preview and committed paste.''')
s=once(s,"    fn editor_group_transaction_final_positions_and_undo(){",'''    fn editor_template_file_roundtrip(){
        let doc=fixture();
        let clip=doc.copy_selection(&[1,2],&[]).unwrap();
        let dir=std::env::temp_dir().join(format!("otpl-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        let path=dir.join("army.otpl");
        doc.save_template(&clip,&path).unwrap();
        assert!(doc.save_template(&clip,&path).is_err());
        let mut loaded=Workspace::load_template(&path,"grass").unwrap();
        assert_eq!(loaded.records,clip.records);assert_eq!(loaded.anchor,clip.anchor);
        loaded.set_template_owner(2).unwrap();
        assert!(loaded.objects.iter().all(|o|o.owner==2));
        loaded.rotate_template(1).unwrap();
        assert_eq!(loaded.anchor,[0,0]);assert_eq!(loaded.objects[0].x,loaded.objects[1].x);
        let mut target=fixture();
        let (next,ids)=target.propose_paste_checked(&loaded,[20,20],None,|_|[1,1],|_,_,_,_|true).unwrap();
        assert_eq!(ids.len(),2);assert_eq!(next.mission.objects.len(),5);
        let old=target.state.bytes.clone();target.commit(next);
        let undo=target.undo_preview().unwrap().unwrap();target.commit_undo(undo);assert_eq!(target.state.bytes,old);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn editor_group_transaction_final_positions_and_undo(){''')
p.write_text(s,encoding="utf-8")

p=root/"frontend/editor/file_dialog.rs"
s=p.read_text(encoding="utf-8")
assert s.count("portrait:bool,media:bool)")==2
s=s.replace("portrait:bool,media:bool)","portrait:bool,media:bool,template_file:bool)")
s=once(s,"let filter:Vec<u16>=if media{",'''let filter:Vec<u16>=if template_file{"Szablony OpenTzara (*.otpl)\\0*.otpl\\0\\0"}else if media{''')
s=once(s,"let title:Vec<u16>=if media{",'''let title:Vec<u16>=if template_file{if save{"Zapisz szablon OpenTzara\\0"}else{"Otwórz szablon OpenTzara\\0"}}else if media{''')
s=once(s,"let ext:Vec<u16>=if media{",'''let ext:Vec<u16>=if template_file{"otpl\\0"}else if media{''')
s=once(s,'cmd.args(["--file-selection",if media{','cmd.args(["--file-selection",if template_file{"--file-filter=Szablony OpenTzara | *.otpl"}else if media{')
for a in ["choose_type(save,initial,owner,false,false,false)","choose_type(save,initial,owner,true,false,false)","choose_type(false,initial,owner,false,true,false)","choose_type(false,initial,owner,false,false,true)"]:
    s=once(s,a,a[:-1]+",false)")
s+='''
pub fn choose_template(save:bool,initial:Option<&Path>,owner:isize)->retzar::Result<Option<PathBuf>>{
    choose_type(save,initial,owner,false,false,false,true)
}
'''
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor/native_dialog.rs"
s=p.read_text(encoding="utf-8")
s+='''
pub fn template_options(owner:isize,players:&[(u8,String)])->Dialog<(u8,Option<u8>)>{
    let mut f=Form{title:"Wstaw szablon".into(),w:280,h:100,controls:vec![]};
    f.label([8,10,110,12],"Obrót układu");
    f.add(7650,[116,8,154,70],"",Kind::Combo(["0°","90°","180°","270°"].map(str::to_owned).to_vec(),0));
    let mut labels=vec!["Oryginalni właściciele".into()];
    labels.extend(players.iter().map(|(id,name)|format!("Gracz {id}: {name}")));
    f.label([8,32,110,12],"Właściciel");
    f.add(7651,[116,30,154,100],"",Kind::Combo(labels,0));
    f.label([8,52,264,16],"Budynki zachowują oryginalną grafikę. Neutralne obiekty zachowują właściciela.");
    f.buttons([162,78,50,14],[220,78,50,14]);
    match show(owner,f){
        Dialog::Accepted(v) if v.len()==2&&v[0]<=3=>{
            let player=if v[1]==0{None}else{players.get(v[1]as usize-1).map(|p|p.0)};
            if v[1]!=0&&player.is_none(){return Dialog::Unavailable;}
            Dialog::Accepted((v[0]as u8,player))
        }
        Dialog::Cancelled=>Dialog::Cancelled,_=>Dialog::Unavailable
    }
}
'''
p.write_text(s,encoding="utf-8")
p=root/"frontend/editor.rs"
s=p.read_text(encoding="utf-8")
s=once(s,"    WallMode,WallFinish,MoveGroup,","    SaveTemplate,LoadTemplate,WallMode,WallFinish,MoveGroup,")
s=once(s,'("Powiel\\tCtrl+D",Action::DuplicateSelection),','("Powiel\\tCtrl+D",Action::DuplicateSelection),("Zapisz zaznaczenie jako szablon...",Action::SaveTemplate),("Moje szablony / import...",Action::LoadTemplate),')
s=once(s,"        Action::WallMode=>{",'''        Action::SaveTemplate=>template_dialog(w,e,true),
        Action::LoadTemplate=>template_dialog(w,e,false),
        Action::WallMode=>{''')
s=once(s,"fn copy_selection(w:&mut World,e:&mut Editor)->bool{",'''fn template_dialog(w:&mut World,e:&mut Editor,save:bool){
    let owner=file_dialog::owner(w);
    let result=(||->Result<Option<Clipboard>>{
        let root=e.output.parent().ok_or("Brak folderu użytkownika")?;
        writable_dir(e,root)?;
        let folder=root.join("editor-templates");
        fs::create_dir_all(&folder)?;writable_dir(e,&folder)?;
        let (ids,trees)=(if e.group.len()>1{e.group.clone()}else{e.selected.into_iter().collect::<Vec<_>>()},e.selected_trees.clone());
        let saved=if save{Some(e.edit.copy_selection(&ids,&trees)?)}else{None};
        let dialog=std::thread::spawn(move||file_dialog::choose_template(save,Some(&folder),owner));
        let Some(path)=dialog.join().map_err(|_|"Błąd okna wyboru szablonu")?? else{return Ok(None);};
        if !path.extension().is_some_and(|s|s.eq_ignore_ascii_case("otpl")){return Err("Wymagane rozszerzenie .otpl".into());}
        if let Some(clip)=saved{
            writable_dir(e,path.parent().ok_or("Brak folderu szablonu")?)?;
            e.edit.save_template(&clip,&path)?;
            e.status=format!("Zapisano {} elementów: {}",clip.len(),path.display());
            return Ok(None);
        }
        let mut clip=Workspace::load_template(&path,&e.edit.state.biome)?;
        let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active)
            .map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
        match native_dialog::template_options(owner,&players){
            native_dialog::Dialog::Accepted((turns,player))=>{
                clip.rotate_template(turns)?;
                if let Some(player)=player{clip.set_template_owner(player)?;}
            }
            native_dialog::Dialog::Cancelled=>return Ok(None),
            native_dialog::Dialog::Unavailable=>return Err("Nie można otworzyć opcji szablonu".into()),
        }
        e.edit.clipboard_paste_allowed()?;
        Ok(Some(clip))
    })();
    match result{
        Ok(Some(clip))=>{
            // Imported templates have no live GPU handles from the source
            // scene. Render their verified footprint preview instead.
            clear_clipboard(w,e);e.clipboard=Some(clip);
            e.wall_points.clear();e.group_move=false;begin_paste(w,e);
            e.status="Szablon: LPM wstaw, PPM anuluj, Ctrl+Z cofnij całość.".into();
        }
        Ok(None)=>{},
        Err(err)=>{e.status=format!("Szablon: {err}");file_dialog::error(owner,&e.status);}
    }
    w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
    e.ui_dirty=true;
}
fn copy_selection(w:&mut World,e:&mut Editor)->bool{''')
s=once(s,"    if let Some(ref cells)=wall_preview{",'''    if e.brush==Brush::Paste&&e.clipboard_visuals.is_empty(){
        if let (Some(cell),Some(clip_data),Some(scene))=(e.hover_cell,e.clipboard.as_ref(),e.opened.as_ref()){
            let valid=e.edit.clipboard_can_paste(clip_data,cell,&scene.library);
            for (pos,[fw,fh]) in clip_data.template_preview(cell,e.edit.state.grid.side,&scene.library){
                let a=screen(pos[0]as f32*32.,-(pos[1]as f32)*32.);
                if let Some(r)=clip(a,a+Vec2::new(fw as f32*32.,fh as f32*32.)/e.scale){
                    draw_selection_corners(&mut c,r,if valid{[245,245,245,255]}else{[215,85,85,255]});
                }
            }
        }
    }
    if let Some(ref cells)=wall_preview{''')
p.write_text(s,encoding="utf-8")
print("Portable template overlay applied")
