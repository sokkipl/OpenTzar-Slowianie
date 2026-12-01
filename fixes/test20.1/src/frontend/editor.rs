//! OpenTzar native map editor: same renderer and loaded assets, no gameplay
//! simulation. One transactional workspace for all tools and undo/redo.
mod file_dialog;
use super::{scene,gpu_image,graphics_settings};
use bevy::{
    camera::{CompositingSpace,visibility::RenderLayers},
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    render::{RenderPlugin,settings::RenderCreation},
    window::{PrimaryWindow,WindowResizeConstraints,WindowCloseRequested},
};
use retzar::{
    Result,assets::GameAssets,bitmap::Bitmap,font::BitmapFont,hud::HudSkin,
    menu::{Menu,Selection},paths::Locations,terrain::Terrain,
    world::{self,ObjectLibrary,editor_catalog::{templates,newmap,workspace::{Workspace,State,Edit,PlayerEdit}}},
};
use std::{fs,path::{Path,PathBuf},sync::Arc};

const TOP:i32=72;
const PANEL:i32=218;
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page{Objects,Terrain,Players,New}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Brush{Select,Place(usize),Neutral(usize),Duplicate(u16),Surface(u8),Tree,Cliff,EraseCliff,Start}
#[derive(Clone,Copy)]
enum Action{
    Open,New,Save,SaveAs,Undo,Redo,Fit,Delete,Copy,Select,Page(Page),Owner(i8),Category,
    Scroll(i8),Brush(Brush),Rotate,Radius(i8),Tree(i8),Cliff(i8),Amount(i32),
    Nation,Active,Color,Team,Computer,Resource(usize,i32),Size(i8),Biome,Create,Blank,
}
#[derive(Clone,Copy)]
struct Rect{x:i32,y:i32,w:i32,h:i32}
impl Rect{
    fn contains(self,p:Vec2)->bool{p.x>=self.x as f32&&p.x<(self.x+self.w)as f32&&p.y>=self.y as f32&&p.y<(self.y+self.h)as f32}
}
#[derive(Resource)]
struct Editor{
    assets:Arc<GameAssets>,skin:HudSkin,font:BitmapFont,edit:Workspace,
    opened:Option<scene::Scene>,pending:Option<scene::PreparedScene>,
    camera:Option<Entity>,overlay:Option<Entity>,marker:Option<Entity>,
    image:Option<Handle<Image>>,ui_dirty:bool,last_size:[i32;2],
    buttons:Vec<(Rect,Action)>,mini:Rect,
    selected:Option<u16>,status:String,center:Vec2,scale:f32,
    output:PathBuf,source_root:PathBuf,stem:String,dirty:bool,
    page:Page,brush:Brush,owner:u8,category:u8,scroll:usize,
    palette:Vec<(usize,String)>,orientation:u8,radius:u8,tree:u8,cliff:u8,amount:u32,
    size_index:usize,biomes:Vec<String>,biome_index:usize,
}
fn prepare(assets:&GameAssets,state:&State,stem:&str)->Result<scene::PreparedScene>{
    let grid=&state.grid;
    let mut terrain=Terrain::load(assets,&state.biome)?;
    terrain.prepare(grid)?;
    let batches=retzar::scene::batches(grid,&terrain)?;
    let cells=terrain.minimap(grid)?;
    let library=ObjectLibrary::load(assets,&terrain.biome)?;
    let mission=state.mission.clone();
    let mut objects=library.build(assets,&mission,grid.side)?;
    world::add_cliffs(assets,grid,&terrain.biome,&mut objects)?;
    world::add_trees(assets,grid,&terrain.biome,&mut objects)?;
    if !objects.missing.is_empty(){return Err(format!("Brak grafik: {}",objects.missing.join("; ")).into());}
    Ok(scene::PreparedScene{
        grid:grid.clone(),side:grid.side,source_entries:Default::default(),restored:None,
        environment:super::environment::Art::load(assets)?,
        selection:Selection::Random{side:grid.side,seed:0},scenario_id:None,
        title:stem.to_owned(),description:String::new(),biome:terrain.biome,selection_color:terrain.selection,
        sheets:terrain.sheets,batches,cells,mission,library,objects,portraits:Default::default(),
    })
}
fn read_map(path:&Path)->Result<Workspace>{
    if !path.extension().is_some_and(|s|s.eq_ignore_ascii_case("wmp")){return Err("Wybierz mape WMP".into());}
    if fs::metadata(path)?.len()>128*1024*1024{return Err("Mapa przekracza limit edytora (128 MB)".into());}
    Workspace::open(fs::read(path)?)
}
fn name(path:&Path)->String{path.file_stem().and_then(|s|s.to_str()).unwrap_or("mapa").to_owned()}
fn start_center(state:&State)->Vec2{
    state.mission.objects.iter().find(|o|o.selectable()).map(|o|Vec2::new(o.x as f32*32.+16.,-(o.y as f32*32.+16.)))
        .unwrap_or(Vec2::new(state.grid.side as f32*16.,-(state.grid.side as f32*16.)))
}
pub(crate) fn run(locations:&Locations,path:Option<&Path>)->Result<()>{
    let menu=Menu::new(&locations.source,&locations.root)?;
    let assets=Arc::new(GameAssets::open_in(&locations.source,retzar::lang::current())?);
    let skin=HudSkin::load(&assets)?;
    let font=BitmapFont::decode(&assets.get("LOCAL/FONTS/ARIAL14B_AA.FNT")?)?;
    let (edit,stem)=if let Some(path)=path{(read_map(path)?,name(path))}
        else{(Workspace::open(newmap::create(128,"grass")?)?,"nowa-mapa".to_owned())};
    let mut biomes=assets.names().iter().filter_map(|s|s.strip_prefix("IMAGES/TERRAIN/")?.strip_suffix(".TERRAIN.INI"))
        .filter(|s|!s.is_empty()&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'))
        .map(|s|s.to_ascii_lowercase()).collect::<Vec<_>>();
    biomes.push("grass".into());biomes.sort();biomes.dedup();
    let biome_index=biomes.iter().position(|s|s==&edit.state.biome).unwrap_or(0);
    let center=start_center(&edit.state)-Vec2::new(PANEL as f32/2.,-TOP as f32/2.);
    let pending=Some(prepare(&assets,&edit.state,&stem)?);
    let e=Editor{
        assets,skin,font,edit,opened:None,pending,camera:None,overlay:None,marker:None,
        image:None,ui_dirty:true,last_size:[0;2],buttons:vec![],mini:Rect{x:0,y:0,w:0,h:0},
        selected:None,status:"Wybierz narzedzie. Esc: zaznaczanie. R: obrot.".into(),center,scale:1.,
        output:locations.root.join("editor-maps"),source_root:fs::canonicalize(&locations.source)?,
        stem,dirty:path.is_none(),page:Page::Objects,brush:Brush::Select,owner:1,category:0,scroll:0,
        palette:vec![],orientation:0,radius:1,tree:5,cliff:0,amount:3000,size_index:2,biomes,biome_index,
    };
    let mut window=Window{title:"OpenTzar - Edytor map | DEV02 ZBIORCZY".into(),resizable:true,
        resize_constraints:WindowResizeConstraints{min_width:800.,min_height:600.,..default()},..default()};
    super::window_settings(&mut window,&menu.settings);
    let graphics=graphics_settings()?;
    App::new().insert_resource(ClearColor(Color::srgb(0.025,0.018,0.012)))
        .add_plugins(DefaultPlugins.set(WindowPlugin{primary_window:Some(window),close_when_requested:false,..default()})
            .set(ImagePlugin::default_nearest())
            .set(RenderPlugin{render_creation:RenderCreation::Automatic(Box::new(graphics)),..default()}))
        .insert_resource(e).add_systems(Startup,setup)
        .add_systems(Update,(update,close_request).chain()).run();
    Ok(())
}
fn close_request(mut messages:MessageReader<WindowCloseRequested>,e:Res<Editor>,mut exit:MessageWriter<AppExit>){
    if messages.read().next().is_some()&&(!e.dirty||retzar::picker::confirm("Zamknac edytor bez zapisu zmian?")){
        exit.write(AppExit::Success);
    }
}
fn setup(w:&mut World){
    w.resource_scope(|w,mut e:Mut<Editor>|{
        let e=&mut *e;
        e.camera=Some(w.spawn((Camera2d,bevy::core_pipeline::tonemapping::Tonemapping::None,
            Msaa::Off,CompositingSpace::Srgb,RenderLayers::layer(1),Transform::from_xyz(e.center.x,e.center.y,0.))).id());
        w.spawn((Camera2d,bevy::core_pipeline::tonemapping::Tonemapping::None,
            Camera{order:1,clear_color:ClearColorConfig::None,..default()},Msaa::Off,CompositingSpace::Srgb,RenderLayers::layer(2)));
        e.overlay=Some(w.spawn((Sprite::from_color(Color::WHITE,Vec2::ONE),Transform::from_xyz(0.,0.,1.),
            RenderLayers::layer(2))).id());
        e.marker=Some(w.spawn((Sprite::from_color(Color::srgba(0.2,0.9,0.3,0.25),Vec2::splat(32.)),
            Transform::from_xyz(0.,0.,450.),Visibility::Hidden,RenderLayers::layer(1))).id());
        if let Some(p)=e.pending.take(){e.opened=Some(scene::install(w,p));}
        refresh_palette(e);
    });
}
fn refresh_palette(e:&mut Editor){
    e.palette.clear();e.scroll=0;
    if let Some(s)=&e.opened{
        if e.category==3{
            e.palette=templates::NEUTRAL_CLASSES.iter().map(|(c,n)|(*c,(*n).into())).collect();
        }else if let Some(k)=e.edit.state.mission.kingdoms.get(e.owner as usize-1).filter(|k|k.active){
            e.palette=templates::candidate_palette(&s.library,k.civilization,templates::nation_class_allowed)
                .into_iter().filter(|(c,_)|e.category==0||(e.category==1&&world::class::is_unit(*c))||
                    (e.category==2&&!world::class::is_unit(*c))).collect();
        }
    }
    e.ui_dirty=true;
}
fn swap_scene(w:&mut World,e:&mut Editor,p:scene::PreparedScene){
    if let Some(old)=e.opened.take(){scene::release(w,old);}
    e.opened=Some(scene::install(w,p));
    if e.selected.is_some_and(|id|!e.edit.state.mission.objects.iter().any(|o|o.id==id)){e.selected=None;}
    e.ui_dirty=true;
}
fn apply(w:&mut World,e:&mut Editor,op:Edit){
    let result=(||->Result<_>{
        let s=e.opened.as_ref().ok_or("Brak sceny")?;
        let p=e.edit.propose(op,&s.library)?;
        let rendered=prepare(&e.assets,&p.state,&e.stem)?;
        Ok((p,rendered))
    })();
    match result{
        Ok((p,rendered))=>{
            e.selected=p.selected.or(e.selected);
            e.edit.commit(p.state);swap_scene(w,e,rendered);
            if matches!(op,Edit::Player{..}|Edit::Blank){refresh_palette(e);}
            e.dirty=true;e.status="Zmiana zaakceptowana przez silnik".into();
        }
        Err(err)=>e.status=format!("Odrzucono: {err}"),
    }
    e.ui_dirty=true;
}
fn history(w:&mut World,e:&mut Editor,undo:bool){
    let result=(||->Result<_>{
        let Some(p)=(if undo{e.edit.undo_preview()?}else{e.edit.redo_preview()?})else{return Ok(None)};
        let rendered=prepare(&e.assets,&p,&e.stem)?;
        Ok(Some((p,rendered)))
    })();
    match result{
        Ok(Some((p,rendered)))=>{
            if undo{e.edit.commit_undo(p);}else{e.edit.commit_redo(p);}
            swap_scene(w,e,rendered);refresh_palette(e);
            e.brush=Brush::Select;e.dirty=true;e.status=if undo{"Cofnieto".into()}else{"Ponowiono".into()};
        }
        Ok(None)=>e.status="Brak dalszych zmian w historii".into(),
        Err(err)=>e.status=format!("Blad historii: {err}"),
    }
    e.ui_dirty=true;
}
fn replace_document(w:&mut World,e:&mut Editor,doc:Workspace,stem:String,dirty:bool)->Result<()>{
    let rendered=prepare(&e.assets,&doc.state,&stem)?;
    e.edit=doc;e.stem=stem;e.dirty=dirty;e.selected=None;e.brush=Brush::Select;
    e.center=start_center(&e.edit.state)-Vec2::new(PANEL as f32/2.,-TOP as f32/2.);e.scale=1.;
    swap_scene(w,e,rendered);refresh_palette(e);e.page=Page::Objects;Ok(())
}
fn writable_dir(e:&Editor,parent:&Path)->Result<()>{
    if fs::canonicalize(parent)?.starts_with(&e.source_root){return Err("Nie zapisujemy w oryginalnym Tzarze".into());}
    Ok(())
}
fn save_map(e:&Editor,dialog:bool)->Result<Option<PathBuf>>{
    writable_dir(e,e.output.parent().ok_or("Brak katalogu zapisu")?)?;
    fs::create_dir_all(&e.output)?;
    writable_dir(e,&e.output)?;
    let target=if dialog{
        let Some(p)=file_dialog::choose(true,Some(&e.output))else{return Ok(None)};
        p
    }else{
        (1..=9999).map(|i|e.output.join(format!("{}-OT-{i:04}.wmp",e.stem))).find(|p|!p.exists()).ok_or("Brak wolnej nazwy")?
    };
    if !target.extension().is_some_and(|s|s.eq_ignore_ascii_case("wmp")){return Err("Wymagane rozszerzenie .wmp".into());}
    writable_dir(e,target.parent().ok_or("Brak katalogu")?)?;
    e.edit.save_as(&target)?;Ok(Some(target))
}
fn race(n:u8)->&'static str{match n{1=>"Europa",2=>"Arabowie",3=>"Azja",4=>"Slowianie",_=>"Nieznana"}}
fn next_nation(n:u8)->u8{
    let ns=world::editor_catalog::selectable_nations();
    ns.iter().position(|&x|x==n).and_then(|i|ns.get((i+1)%ns.len())).copied().unwrap_or(1)
}
fn player(w:&mut World,e:&mut Editor,change:PlayerEdit){let owner=e.owner;apply(w,e,Edit::Player{owner,change});}
fn step_u8(v:u8,d:i8,max:u8)->u8{(v as i32+d as i32).rem_euclid(max as i32+1)as u8}
fn act(w:&mut World,e:&mut Editor,a:Action,size:Vec2){
    match a{
        Action::Open=>{
            if !e.dirty||retzar::picker::confirm("Otworzyc inna mape bez zapisu zmian?"){
                if let Some(p)=file_dialog::choose(false,Some(&e.output)){
                    match read_map(&p).and_then(|doc|replace_document(w,e,doc,name(&p),false)){
                        Ok(())=>e.status="Wczytano mape WMP".into(),Err(err)=>e.status=format!("Blad otwarcia: {err}"),
                    }
                }
            }
        }
        Action::New=>{e.page=Page::New;e.brush=Brush::Select;}
        Action::Create=>{
            if !e.dirty||retzar::picker::confirm("Utworzyc nowa mape bez zapisu zmian?"){
                let biome=e.biomes[e.biome_index].clone();
                match newmap::create(newmap::SIZES[e.size_index],&biome).and_then(Workspace::open)
                    .and_then(|doc|replace_document(w,e,doc,"nowa-mapa".into(),true)){
                    Ok(())=>e.status="Nowa mapa. Ustaw graczy i dodaj obiekty.".into(),
                    Err(err)=>e.status=format!("Blad nowej mapy: {err}"),
                }
            }
        }
        Action::Blank=>{if retzar::picker::confirm("Usunac wszystkie obiekty? Mozna cofnac."){apply(w,e,Edit::Blank);}}
        Action::Save|Action::SaveAs=>match save_map(e,matches!(a,Action::SaveAs)){
            Ok(Some(p))=>{e.status=format!("Zapisano: {}",p.display());e.dirty=false;}
            Ok(None)=>(),Err(err)=>e.status=format!("Blad zapisu: {err}"),
        },
        Action::Undo=>history(w,e,true),Action::Redo=>history(w,e,false),
        Action::Fit=>{
            let side=e.edit.state.grid.side as f32*32.;
            e.scale=(side/(size.x-PANEL as f32).min(size.y-TOP as f32).max(64.)).clamp(0.5,64.);
            e.center=Vec2::new(side/2.,-side/2.)-Vec2::new(PANEL as f32/2.,-TOP as f32/2.)*e.scale;
        }
        Action::Delete=>{if let Some(id)=e.selected{apply(w,e,Edit::Delete{id});e.brush=Brush::Select;}}
        Action::Copy=>{if let Some(id)=e.selected{e.brush=Brush::Duplicate(id);e.status="LPM: wstaw kopie obiektu".into();}}
        Action::Select=>e.brush=Brush::Select,
        Action::Page(p)=>{e.page=p;e.brush=Brush::Select;},
        Action::Owner(d)=>{e.owner=step_u8(e.owner-1,d,7)+1;e.brush=Brush::Select;refresh_palette(e);}
        Action::Category=>{e.category=(e.category+1)%4;e.brush=Brush::Select;refresh_palette(e);}
        Action::Scroll(d)=>{e.scroll=(e.scroll as i32+d as i32).clamp(0,e.palette.len().saturating_sub(1)as i32)as usize;}
        Action::Brush(b)=>{e.brush=b;}
        Action::Rotate=>{e.orientation=(e.orientation+1)%4;if e.brush==Brush::Cliff{e.cliff=(e.cliff+1)%84;}}
        Action::Radius(d)=>e.radius=(e.radius as i32+d as i32).clamp(0,8)as u8,
        Action::Tree(d)=>{e.tree=step_u8(e.tree,d,31);e.brush=Brush::Tree;}
        Action::Cliff(d)=>{e.cliff=step_u8(e.cliff,d,83);e.brush=Brush::Cliff;}
        Action::Amount(d)=>e.amount=(e.amount as i64+d as i64).clamp(100,1_000_000)as u32,
        Action::Size(d)=>e.size_index=(e.size_index as i32+d as i32).rem_euclid(newmap::SIZES.len()as i32)as usize,
        Action::Biome=>e.biome_index=(e.biome_index+1)%e.biomes.len(),
        Action::Nation|Action::Active|Action::Color|Action::Team|Action::Computer|Action::Resource(..)=>{
            if let Some(k)=e.edit.state.mission.kingdoms.get(e.owner as usize-1){
                let change=match a{
                    Action::Nation=>PlayerEdit::Nation(next_nation(k.civilization)),
                    Action::Active=>PlayerEdit::Active(!k.active),
                    Action::Color=>PlayerEdit::Color(k.color%8+1),
                    Action::Team=>PlayerEdit::Team((k.team+1)%5),
                    Action::Computer=>PlayerEdit::Computer(!k.computer),
                    Action::Resource(i,d)=>{let mut res=k.resources;res[i]=(res[i]as i64+d as i64).clamp(0,1_000_000_000)as u32;PlayerEdit::Resources(res)},
                    _=>unreachable!(),
                };
                player(w,e,change);
            }
        }
    }
    e.ui_dirty=true;
}
fn click_map(w:&mut World,e:&mut Editor,p:Vec2,size:Vec2,left:bool,right:bool){
    let point=e.center+Vec2::new(p.x-size.x/2.,size.y/2.-p.y)*e.scale;
    let x=(point.x/32.).floor();let y=(-point.y/32.).floor();
    let n=e.edit.state.grid.side as f32;
    if x<0.||y<0.||x>=n||y>=n{return;}
    let cell=[x as u16,y as u16];
    if right&&e.brush!=Brush::Select{e.brush=Brush::Select;e.ui_dirty=true;return;}
    if left&&e.brush==Brush::Select{
        e.selected=e.opened.as_ref().and_then(|s|retzar::selection::pointed(&s.mission,&s.library,&s.visuals,
            [point.x,point.y],|_,o|o.id!=0&&o.selectable()).and_then(|i|s.mission.objects.get(i).map(|o|o.id)));
        e.ui_dirty=true;return;
    }
    let op=if right{e.selected.map(|id|Edit::Move{id,cell})}
        else if left{match e.brush{
            Brush::Select=>None,Brush::Place(class_id)=>Some(Edit::Place{owner:e.owner,class_id,cell,orientation:e.orientation}),
            Brush::Neutral(class_id)=>Some(Edit::Neutral{class_id,cell,amount:e.amount}),
            Brush::Duplicate(id)=>Some(Edit::Duplicate{id,cell}),
            Brush::Surface(kind)=>Some(Edit::Paint{cell,kind,radius:e.radius}),
            Brush::Tree=>Some(Edit::Tree{cell,image:e.tree}),
            Brush::Cliff=>Some(Edit::Cliff{cell,frame:Some(e.cliff)}),
            Brush::EraseCliff=>Some(Edit::Cliff{cell,frame:None}),
            Brush::Start=>Some(Edit::Player{owner:e.owner,change:PlayerEdit::Start(cell)}),
        }}else{None};
    if let Some(op)=op{apply(w,e,op);}
}
fn update(w:&mut World){
    let (size,cursor)={
        let mut q=w.query_filtered::<&Window,With<PrimaryWindow>>();
        let Ok(win)=q.single(w)else{return};
        (Vec2::new(win.width(),win.height()),win.cursor_position())
    };
    if size.x<1.||size.y<1.{return;}
    let (left,right,actions,pan)={
        let mouse=w.resource::<ButtonInput<MouseButton>>();let keys=w.resource::<ButtonInput<KeyCode>>();
        let ctrl=keys.pressed(KeyCode::ControlLeft)||keys.pressed(KeyCode::ControlRight);
        let shift=keys.pressed(KeyCode::ShiftLeft)||keys.pressed(KeyCode::ShiftRight);
        let mut a=Vec::new();
        if ctrl&&keys.just_pressed(KeyCode::KeyS){a.push(if shift{Action::SaveAs}else{Action::Save});}
        if ctrl&&keys.just_pressed(KeyCode::KeyO){a.push(Action::Open);}
        if ctrl&&keys.just_pressed(KeyCode::KeyN){a.push(Action::New);}
        if ctrl&&keys.just_pressed(KeyCode::KeyZ){a.push(Action::Undo);}
        if ctrl&&keys.just_pressed(KeyCode::KeyY){a.push(Action::Redo);}
        if ctrl&&keys.just_pressed(KeyCode::KeyD){a.push(Action::Copy);}
        if keys.just_pressed(KeyCode::Delete){a.push(Action::Delete);}
        if keys.just_pressed(KeyCode::Home){a.push(Action::Fit);}
        if keys.just_pressed(KeyCode::Escape){a.push(Action::Select);}
        if keys.just_pressed(KeyCode::KeyR){a.push(Action::Rotate);}
        let x=keys.pressed(KeyCode::ArrowRight)as i32-keys.pressed(KeyCode::ArrowLeft)as i32;
        let y=keys.pressed(KeyCode::ArrowUp)as i32-keys.pressed(KeyCode::ArrowDown)as i32;
        (mouse.just_pressed(MouseButton::Left),mouse.just_pressed(MouseButton::Right),a,Vec2::new(x as f32,y as f32))
    };
    let scroll=w.resource::<AccumulatedMouseScroll>().delta.y;
    let dt=w.resource::<Time>().delta_secs().min(0.1);
    w.resource_scope(|w,mut e:Mut<Editor>|{
        let e=&mut *e;
        for a in actions{act(w,e,a,size);}
        let speed=450.*dt*e.scale;
        e.center+=pan*speed;
        if scroll!=0.{
            if cursor.is_some_and(|p|p.x<PANEL as f32&&p.y>TOP as f32)&&e.page==Page::Objects{
                act(w,e,Action::Scroll(if scroll>0.{-3}else{3}),size);
            }else{e.scale=(e.scale*1.15f32.powf(-scroll.clamp(-4.,4.))).clamp(0.5,64.);}
        }
        let edge=e.edit.state.grid.side as f32*32.;
        e.center=e.center.clamp(Vec2::new(-edge/2.,-edge*1.5),Vec2::new(edge*1.5,edge/2.));
        if let Some(p)=cursor{
            if p.y<TOP as f32||p.x<PANEL as f32{
                if left{
                    if e.mini.contains(p){
                        let uv=Vec2::new((p.x-e.mini.x as f32)/e.mini.w as f32,(p.y-e.mini.y as f32)/e.mini.h as f32);
                        e.center=Vec2::new(uv.x*edge,-uv.y*edge)-Vec2::new(PANEL as f32/2.,-TOP as f32/2.)*e.scale;
                    }else if let Some(a)=e.buttons.iter().find(|(r,_)|r.contains(p)).map(|(_,a)|*a){act(w,e,a,size);}
                }
            }else if left||right{click_map(w,e,p,size,left,right);}
        }
        if let Some(mut t)=w.get_mut::<Transform>(e.camera.unwrap()){t.translation.x=e.center.x;t.translation.y=e.center.y;}
        if let Some(mut p)=w.get_mut::<Projection>(e.camera.unwrap()){
            if let Projection::Orthographic(p)=&mut *p{p.scale=e.scale;}
        }
        refresh_ui(w,e,size);
    });
}
struct Canvas<'a>{image:Bitmap,font:&'a BitmapFont,buttons:Vec<(Rect,Action)>}
impl Canvas<'_>{
    fn fill(&mut self,r:Rect,color:[u8;4]){
        let w=self.image.width as i32;let h=self.image.height as i32;
        for y in r.y.max(0)..(r.y+r.h).min(h){for x in r.x.max(0)..(r.x+r.w).min(w){
            let i=(y*w+x)as usize*4;self.image.rgba[i..i+4].copy_from_slice(&color);
        }}
    }
    fn text(&mut self,x:i32,y:i32,max:i32,s:&str,c:[u8;3]){
        let mut t=s.to_owned();
        if self.font.measure(&t)>max.max(0)as usize{
            while !t.is_empty()&&self.font.measure(&format!("{t}..."))>max.max(0)as usize{t.pop();}
            t.push_str("...");
        }
        self.font.draw(&mut self.image.rgba,self.image.width as usize,self.image.height as usize,&t,x,y,c);
    }
    fn button(&mut self,r:Rect,label:&str,a:Action,active:bool){
        self.fill(r,[31,27,23,255]);
        self.fill(Rect{x:r.x+1,y:r.y+1,w:r.w-2,h:r.h-2},if active{[104,82,43,255]}else{[67,58,48,255]});
        self.text(r.x+5,r.y+((r.h-16)/2).max(1),r.w-10,label,[241,219,168]);
        self.buttons.push((r,a));
    }
    fn blit(&mut self,x:i32,y:i32,b:&Bitmap){
        let w=self.image.width as i32;let h=self.image.height as i32;
        for sy in 0..b.height as i32{for sx in 0..b.width as i32{
            let (dx,dy)=(x+sx,y+sy);if dx<0||dy<0||dx>=w||dy>=h{continue;}
            let i=(dy*w+dx)as usize*4;let j=(sy*b.width as i32+sx)as usize*4;
            self.image.rgba[i..i+4].copy_from_slice(&b.rgba[j..j+4]);
        }}
    }
}
fn label_brush(e:&Editor)->String{match e.brush{
    Brush::Select=>"Zaznaczanie / PPM przenies".into(),
    Brush::Place(c)|Brush::Neutral(c)=>e.palette.iter().find(|(id,_)|*id==c).map(|(_,s)|format!("Wstaw: {s}")).unwrap_or("Wstaw obiekt".into()),
    Brush::Duplicate(id)=>format!("Kopia #{id}"),Brush::Surface(k)=>format!("Teren {k}, pedzel {}",e.radius),
    Brush::Tree=>format!("Drzewo {}",e.tree),Brush::Cliff=>format!("Klif {}",e.cliff),
    Brush::EraseCliff=>"Usun klif".into(),Brush::Start=>"Ustaw start gracza".into(),
}}
fn refresh_ui(w:&mut World,e:&mut Editor,size:Vec2){
    let selected=e.opened.as_ref().and_then(|s|s.mission.objects.iter().find(|o|Some(o.id)==e.selected).map(|o|(o,s)));
    let mark=e.marker.unwrap();
    let mut info="Brak zaznaczenia".to_owned();
    if let Some((o,s))=selected{
        info=format!("{} #{} | G{} | {} | HP {}/{} | {},{}",s.library.class_label(o),o.id,o.owner,race(o.civilization),o.health,o.max_health,o.x,o.y);
        let [fw,fh]=if o.building()||matches!(o.class,world::class::RES_GOLD|world::class::RES_STONE){s.library.cell_footprint(o)}
            else if o.class==world::class::FISHPATCH{[2,2]}else{world::unit_cells(o.class)};
        let sz=Vec2::new(fw as f32*32.,fh as f32*32.);
        if let Some(mut sprite)=w.get_mut::<Sprite>(mark){sprite.custom_size=Some(sz);}
        if let Some(mut t)=w.get_mut::<Transform>(mark){t.translation.x=o.x as f32*32.+sz.x/2.;t.translation.y=-(o.y as f32*32.+sz.y/2.);}
        if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Visible;}
    }else if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Hidden;}
    let dims=[size.x.round()as i32,size.y.round()as i32];
    if !e.ui_dirty&&e.last_size==dims{return;}
    let [width,height]=dims;
    if width<640||height<480||width>8192||height>8192{return;}
    let bg=e.skin.background(width,height,true);
    let mut c=Canvas{image:bg,font:&e.font,buttons:vec![]};
    // Keep original stone borders, darken controls for legible small fonts.
    c.fill(Rect{x:0,y:30,w:width,h:TOP-30},[46,40,33,255]);
    c.fill(Rect{x:4,y:TOP,w:PANEL-8,h:height-TOP-4},[45,40,35,255]);
    let mut tx=6;
    for (label,a,bw) in [("Nowa",Action::New,58),("Otworz",Action::Open,70),("Zapisz",Action::Save,68),
        ("Zapisz jako",Action::SaveAs,92),("Cofnij",Action::Undo,62),("Ponow",Action::Redo,62),
        ("Usun",Action::Delete,55),("Kopiuj",Action::Copy,62),("Cala mapa",Action::Fit,84)]{
        c.button(Rect{x:tx,y:3,w:bw,h:25},label,a,false);tx+=bw+3;
    }
    c.text(8,33,width-16,&format!("{} | {} | {}",if e.dirty{"*"}else{""},e.stem,info),[243,220,172]);
    c.text(8,51,width-16,&format!("{}  -  {}",label_brush(e),e.status),[224,224,216]);
    for (x,p,label) in [(7,Page::Objects,"Obiekty"),(75,Page::Terrain,"Teren"),(143,Page::Players,"Gracze")]{
        c.button(Rect{x,y:TOP+6,w:66,h:25},label,Action::Page(p),e.page==p);
    }
    let y0=TOP+37;
    c.button(Rect{x:7,y:y0,w:27,h:24},"<",Action::Owner(-1),false);
    c.button(Rect{x:184,y:y0,w:27,h:24},">",Action::Owner(1),false);
    let k=e.edit.state.mission.kingdoms.get(e.owner as usize-1);
    c.text(40,y0+4,140,&format!("G{}: {}",e.owner,k.map_or("?",|k|race(k.civilization))),[242,224,183]);
    c.button(Rect{x:7,y:y0+28,w:204,h:24},"Zaznaczanie (Esc)",Action::Select,e.brush==Brush::Select);
    let y=y0+58;
    let mini_size=144.min((height-435).max(0));
    let mini=Rect{x:(PANEL-mini_size)/2,y:height-mini_size-12,w:mini_size,h:mini_size};
    let end=if mini_size>=60{mini.y-8}else{height-6};
    match e.page{
        Page::Objects=>{
            let cat=["Wszystko","Jednostki","Budynki","Surowce / natura"][e.category as usize];
            c.button(Rect{x:7,y,w:204,h:24},cat,Action::Category,false);
            if e.category==3{
                c.button(Rect{x:7,y:y+27,w:31,h:23},"-",Action::Amount(-500),false);
                c.text(43,y+30,135,&format!("Ilosc {}",e.amount),[242,225,182]);
                c.button(Rect{x:180,y:y+27,w:31,h:23},"+",Action::Amount(500),false);
            }else{
                c.button(Rect{x:7,y:y+27,w:204,h:23},&format!("Obrot R: {}",e.orientation),Action::Rotate,false);
            }
            let start=y+54;
            let rows=((end-start-27)/24).max(0)as usize;
            e.scroll=e.scroll.min(e.palette.len().saturating_sub(rows.max(1)));
            if e.palette.is_empty(){c.text(10,start,198,"Brak klas / aktywnego gracza",[245,192,125]);}
            for (i,(id,label)) in e.palette.iter().skip(e.scroll).take(rows).enumerate(){
                let brush=if e.category==3{Brush::Neutral(*id)}else{Brush::Place(*id)};
                c.button(Rect{x:7,y:start+i as i32*24,w:204,h:23},label,Action::Brush(brush),e.brush==brush);
            }
            c.button(Rect{x:7,y:end-25,w:36,h:23},"^",Action::Scroll(-(rows.max(1).min(127)as i8)),false);
            c.text(50,end-21,115,&format!("{} / {}",(e.scroll+1).min(e.palette.len()),e.palette.len()),[225,216,198]);
            c.button(Rect{x:175,y:end-25,w:36,h:23},"v",Action::Scroll(rows.max(1).min(127)as i8),false);
        }
        Page::Terrain=>{
            c.text(9,y,198,"Pedzel powierzchni",[242,224,183]);
            for i in 0..8u8{
                let b=Brush::Surface(i);
                c.button(Rect{x:7+(i%2)as i32*103,y:y+21+(i/2)as i32*24,w:101,h:23},
                    &if i==0{"Woda (0)".into()}else{format!("Teren {i}")},Action::Brush(b),e.brush==b);
            }
            let yy=y+121;
            c.button(Rect{x:7,y:yy,w:31,h:23},"-",Action::Radius(-1),false);
            c.text(43,yy+4,135,&format!("Promien {}",e.radius),[242,224,183]);
            c.button(Rect{x:180,y:yy,w:31,h:23},"+",Action::Radius(1),false);
            c.button(Rect{x:7,y:yy+29,w:31,h:23},"-",Action::Tree(-1),false);
            c.button(Rect{x:41,y:yy+29,w:136,h:23},&format!("Drzewo {}",e.tree),Action::Brush(Brush::Tree),e.brush==Brush::Tree);
            c.button(Rect{x:180,y:yy+29,w:31,h:23},"+",Action::Tree(1),false);
            c.text(9,yy+55,198,"Drzewo 0 usuwa drzewa",[216,206,190]);
            c.button(Rect{x:7,y:yy+75,w:31,h:23},"-",Action::Cliff(-1),false);
            c.button(Rect{x:41,y:yy+75,w:136,h:23},&format!("Klif {}",e.cliff),Action::Brush(Brush::Cliff),e.brush==Brush::Cliff);
            c.button(Rect{x:180,y:yy+75,w:31,h:23},"+",Action::Cliff(1),false);
            c.button(Rect{x:7,y:yy+102,w:204,h:23},"Usun klif",Action::Brush(Brush::EraseCliff),e.brush==Brush::EraseCliff);
        }
        Page::Players=>{
            if let Some(k)=k{
                let values=[(format!("Aktywny: {}",if k.active{"tak"}else{"nie"}),Action::Active),
                    (format!("Nacja: {}",race(k.civilization)),Action::Nation),
                    (format!("Kolor: {}",k.color),Action::Color),(format!("Druzyna: {}",k.team),Action::Team),
                    (format!("Komputer: {}",if k.computer{"tak"}else{"nie"}),Action::Computer)];
                for (i,(s,a)) in values.iter().enumerate(){c.button(Rect{x:7,y:y+i as i32*25,w:204,h:24},s,*a,false);}
                for (i,n) in ["Zloto","Kamien","Zywnosc","Drewno"].iter().enumerate(){
                    let yy=y+129+i as i32*25;
                    c.button(Rect{x:7,y:yy,w:25,h:23},"-",Action::Resource(i,-500),false);
                    c.text(36,yy+4,139,&format!("{n}: {}",k.resources[i]),[242,224,183]);
                    c.button(Rect{x:184,y:yy,w:27,h:23},"+",Action::Resource(i,500),false);
                }
                c.button(Rect{x:7,y:y+232,w:204,h:24},"Punkt startowy",Action::Brush(Brush::Start),e.brush==Brush::Start);
            }
        }
        Page::New=>{
            c.text(9,y,198,"Nowa mapa WMP",[242,224,183]);
            c.button(Rect{x:7,y:y+24,w:31,h:23},"-",Action::Size(-1),false);
            c.text(43,y+28,132,&format!("{} x {}",newmap::SIZES[e.size_index],newmap::SIZES[e.size_index]),[242,224,183]);
            c.button(Rect{x:180,y:y+24,w:31,h:23},"+",Action::Size(1),false);
            c.button(Rect{x:7,y:y+52,w:204,h:24},&format!("Biom: {}",e.biomes[e.biome_index]),Action::Biome,false);
            c.button(Rect{x:7,y:y+82,w:204,h:27},"Utworz mape",Action::Create,false);
            c.button(Rect{x:7,y:y+116,w:204,h:25},"Wyczysc obiekty obecnej",Action::Blank,false);
        }
    }
    // Reserve minimap only on the catalog page or roomy windows.
    e.mini=if mini_size>=60&&(e.page==Page::Objects||height>=780){mini}else{Rect{x:0,y:0,w:0,h:0}};
    if e.mini.w>0{
        if let Some(s)=&e.opened{
            let m=s.cells.nearest(e.mini.w as u32,e.mini.h as u32);
            c.blit(e.mini.x,e.mini.y,&m);
        }
    }
    e.buttons=c.buttons;
    let im=w.resource_mut::<Assets<Image>>().add(gpu_image(c.image));
    if let Some(mut s)=w.get_mut::<Sprite>(e.overlay.unwrap()){s.image=im.clone();s.custom_size=Some(size);}
    if let Some(old)=e.image.replace(im){w.resource_mut::<Assets<Image>>().remove(old.id());}
    e.last_size=dims;e.ui_dirty=false;
}
