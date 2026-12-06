//! OpenTzar native map editor: same renderer and loaded assets, no gameplay
//! simulation. One transactional workspace for all tools and undo/redo.
mod file_dialog;
mod ui_font;
mod native_menu;
mod original_art;
mod native_dialog;
use ui_font::UiFont;
use super::{scene,gpu_image,graphics_settings};
use bevy::{
    camera::{CompositingSpace,visibility::RenderLayers},
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    render::{RenderPlugin,settings::RenderCreation},
    window::{PrimaryWindow,WindowResizeConstraints,WindowCloseRequested},
};
use retzar::{
    Result,assets::GameAssets,bitmap::Bitmap,font::BitmapFont,
    menu::{Menu,Selection},paths::Locations,terrain::Terrain,
    world::{self,ObjectLibrary,editor_catalog::{templates,newmap,workspace::{Workspace,State,Edit,PlayerEdit,Clipboard,MAX_CLIPBOARD_ITEMS}}},
};
use std::{fs,path::{Path,PathBuf},sync::Arc};

const TOP:i32=52;
const PANEL:i32=282;
const STATUS:i32=26;
const BOTTOM:i32=STATUS+16;
const SCROLL:i32=16;
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page{Objects,Terrain,Players,New,Properties,Locator}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Brush{Select,Place(u8,usize),Scenery(usize),Neutral(usize),Duplicate(u16),Paste,Surface(u8),Tree,Cliff,EraseCliff,Start}
#[derive(Clone,Copy)]
enum Action{
    Open,New,Save,SaveAs,CampaignEditor,Undo,Redo,Fit,Delete,Copy,Paste,DuplicateSelection,Select,Page(Page),Owner(i8),Category,
    Scroll(i8),Brush(Brush),Rotate,RotateLeft,Radius(i8),Tree(i8),Cliff(i8),Amount(i32),
    Nation,Active,Color,Team,Computer,Resource(usize,i32),Size(i8),Biome,Create,Blank,
    Tab(u8),OwnerPick(u8),Group(u8),TerrainGroup(u8),Menu(u8),Mini,CloseDialog,RadiusSet(u8),Properties,Help,Pan,
    ToggleToolbar,TogglePlayers,ToggleBrushes,ToggleWorkspace,ToggleStatus,Locate(u16),LocatorPage(i8),TreePick(u8),CliffPick(u8),DockWorkspace(bool),ObjectIdentity,UnitLevel,CampaignCarry,InitialInventory,Equipment,ImportPortrait(usize),KingdomResources,KingdomTechnology,KingdomAi,InitialDiplomacy,ScenarioSettings,ScriptInspector,CreateConversation,EditConversation,ImportStoryAsset,CreateTrigger,AppendTriggerAction,EditTriggerStep,EditTriggerMessage,EditTriggerTimer,EditTriggerSpawn,PickSpawnArea,RemoveTrigger,
}
#[derive(Clone,Copy)]
struct Rect{x:i32,y:i32,w:i32,h:i32}
impl Rect{
    fn contains(self,p:Vec2)->bool{p.x>=self.x as f32&&p.x<(self.x+self.w)as f32&&p.y>=self.y as f32&&p.y<(self.y+self.h)as f32}
}
#[derive(Resource)]
struct Editor{
    opening:Option<std::thread::JoinHandle<Result<Option<OpenedMap>>>>,
    show_toolbar:bool,show_players:bool,show_brushes:bool,show_workspace:bool,show_status:bool,
    workspace_width:i32,workspace_right:bool,resize_workspace:bool,locator_offset:usize,
    last_folder:PathBuf,campaign_folder:PathBuf,
    assets:Arc<GameAssets>,font:UiFont,original_art:original_art::OriginalArt,edit:Workspace,
    opened:Option<scene::Scene>,pending:Option<scene::PreparedScene>,
    camera:Option<Entity>,overlay:Option<Entity>,marker:Option<Entity>,
    image:Option<Handle<Image>>,ui_dirty:bool,last_size:[i32;2],last_pixels:[u32;2],
    buttons:Vec<(Rect,Action)>,mini:Rect,
    selected:Option<u16>,group:Vec<u16>,marquee:Option<(Vec2,Vec2)>,
    selected_trees:Vec<[u16;2]>,
    clipboard:Option<Clipboard>,clipboard_visuals:Vec<(Sprite,Transform)>,
    clipboard_images:Vec<Handle<Image>>,paste_entities:Vec<Entity>,paste_preview_cell:Option<[u16;2]>,
    picking_spawn_area:bool,spawn_area_start:Option<[u16;2]>,picked_spawn_area:Option<[u16;4]>,
    status:String,center:Vec2,scale:f32,
    pan_mode:bool,pan_drag:Option<(Vec2,bool)>,toolbar_hint:Option<&'static str>,
    output:PathBuf,source_root:PathBuf,stem:String,dirty:bool,
    page:Page,brush:Brush,owner:u8,category:u8,scroll:usize,
    palette:Vec<(u8,usize,String)>,expanded:[bool;256],terrain_groups:[bool;4],popup:Option<u8>,show_minimap:bool,hover_cell:Option<[u16;2]>,drag:Option<(u16,bool)>,last_paint:Option<[u16;2]>,orientation:u8,radius:u8,tree:u8,cliff:u8,amount:u32,
    size_index:usize,biomes:Vec<String>,biome_index:usize,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Layout{panel:i32,top:i32,status:i32,bottom:i32,right:bool}
impl Layout{
    fn new(panel:i32,bars:bool,status:bool)->Self{
        let status=if status{STATUS}else{0};
        Self{panel,top:if bars{TOP}else{21},status,bottom:status+SCROLL,right:false}
    }
    fn dock(mut self,right:bool)->Self{self.right=right;self}
    fn map_left(self)->i32{if self.right{0}else{self.panel}}
    fn map_right(self,width:i32)->i32{width-SCROLL-if self.right{self.panel}else{0}}
    fn panel_x(self,width:i32)->i32{if self.right{width-self.panel}else{0}}
    fn panel_contains(self,p:Vec2,size:Vec2)->bool{self.panel>0&&p.x>=self.panel_x(size.x as i32)as f32&&p.x<(self.panel_x(size.x as i32)+self.panel)as f32&&p.y>=self.top as f32}
    fn resize_edge(self,p:Vec2,size:Vec2)->bool{
        let x=if self.right{self.panel_x(size.x as i32)}else{self.panel-5};
        self.panel>0&&p.x>=x as f32&&p.x<(x+5)as f32&&p.y>=self.top as f32&&p.y<size.y-self.bottom as f32
    }
    fn offset(self)->Vec2{Vec2::new((if self.right{-self.panel-SCROLL}else{self.panel-SCROLL})as f32/2.,-(self.top-self.bottom) as f32/2.)}
    fn viewport(self,size:Vec2)->Vec2{Vec2::new(size.x-(self.panel+SCROLL)as f32,size.y-(self.top+self.bottom)as f32)}
    fn map_contains(self,p:Vec2,size:Vec2)->bool{
        p.x>=self.map_left()as f32&&p.y>=self.top as f32&&p.x<(self.map_right(size.x as i32))as f32&&p.y<size.y-self.bottom as f32
    }
    fn minimap_bounds(self,size:Vec2,center:Vec2,scale:f32,edge:f32)->[f32;4]{
        let center=center+self.offset()*scale;
        let half=self.viewport(size).max(Vec2::ZERO)*scale/2.;
        [(center.x-half.x)/edge,(-center.y-half.y)/edge,(center.x+half.x)/edge,(-center.y+half.y)/edge].map(|v|v.clamp(0.,1.))
    }
}
impl Editor{
    fn players_bar(&self)->bool{self.show_players&&self.category!=0}
    fn brushes_bar(&self)->bool{self.show_brushes&&self.category==0}
    fn layout(&self)->Layout{Layout::new(if self.show_workspace{self.workspace_width}else{0},self.show_toolbar||self.players_bar()||self.brushes_bar(),self.show_status).dock(self.workspace_right)}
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
    let font=UiFont::new(BitmapFont::decode(&assets.get("LOCAL/FONTS/ARIAL14B_AA.FNT")?)?);
    let (edit,stem)=if let Some(path)=path{(read_map(path)?,name(path))}
        else{(Workspace::open(newmap::create(128,"grass")?)?,"nowa-mapa".to_owned())};
    let mut biomes=assets.names().iter().filter_map(|s|s.strip_prefix("IMAGES/TERRAIN/")?.strip_suffix(".TERRAIN.INI"))
        .filter(|s|!s.is_empty()&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'))
        .map(|s|s.to_ascii_lowercase()).collect::<Vec<_>>();
    biomes.push("grass".into());biomes.sort();biomes.dedup();
    let biome_index=biomes.iter().position(|s|s==&edit.state.biome).unwrap_or(0);
    let center=start_center(&edit.state)-Layout::new(PANEL,true,true).offset();
    let pending=Some(prepare(&assets,&edit.state,&stem)?);
    let original_art=original_art::load(&locations.source);
    // Report only command mappings, not extracted proprietary images.
    if fs::create_dir_all(&locations.root).is_ok(){let _=fs::write(locations.root.join("editor-original-art.log"),&original_art.report);}
    let e=Editor{
        show_toolbar:true,show_players:true,show_brushes:true,show_workspace:true,show_status:true,
        workspace_width:PANEL,workspace_right:false,resize_workspace:false,locator_offset:0,
        opening:None,last_folder:path.and_then(Path::parent).map(Path::to_owned).unwrap_or_else(||locations.root.join("editor-maps")),campaign_folder:locations.root.join("editor-campaigns"),
        assets,font,original_art,edit,opened:None,pending,camera:None,overlay:None,marker:None,
        image:None,ui_dirty:true,last_size:[0;2],last_pixels:[0;2],buttons:vec![],mini:Rect{x:0,y:0,w:0,h:0},
        pan_mode:false,pan_drag:None,toolbar_hint:None,selected:None,group:vec![],marquee:None,selected_trees:vec![],clipboard:None,clipboard_visuals:vec![],clipboard_images:vec![],paste_entities:vec![],paste_preview_cell:None,picking_spawn_area:false,spawn_area_start:None,picked_spawn_area:None,status:"Wybierz narzędzie. Esc: zaznaczanie. R: obrót.".into(),center,scale:1.,
        output:locations.root.join("editor-maps"),source_root:fs::canonicalize(&locations.source)?,
        stem,dirty:false,page:Page::Objects,brush:Brush::Select,owner:1,category:1,scroll:0,
        palette:vec![],expanded:[false;256],terrain_groups:[true,false,false,false],popup:None,show_minimap:false,hover_cell:None,drag:None,last_paint:None,orientation:0,radius:1,tree:5,cliff:0,amount:3000,size_index:2,biomes,biome_index,
    };
    let mut window=Window{title:"OpenTzar - Edytor map i kampanii (DEV)".into(),resizable:true,
        resize_constraints:WindowResizeConstraints{min_width:800.,min_height:600.,..default()},..default()};
    super::window_settings(&mut window,&menu.settings);
    // The map editor is a resizable desktop tool, independent of game fullscreen.
    window.mode=bevy::window::WindowMode::Windowed;
    window.set_maximized(true);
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
        for nation in world::editor_catalog::selectable_nations(){
            let list=templates::candidate_palette(&s.library,nation,templates::nation_class_allowed);
            e.palette.extend(list.into_iter().map(|(class_id,label)|(nation,class_id,label)));
        }
    }
    e.ui_dirty=true;
}
fn swap_scene(w:&mut World,e:&mut Editor,p:scene::PreparedScene){
    e.paste_preview_cell=None;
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
            e.brush=Brush::Select;e.dirty=true;e.status=if undo{"Cofnieto".into()}else{"Ponówiono".into()};
        }
        Ok(None)=>e.status="Brak dalszych zmian w historii".into(),
        Err(err)=>e.status=format!("Blad historii: {err}"),
    }
    e.ui_dirty=true;
}
struct OpenedMap{path:PathBuf,doc:Workspace,rendered:scene::PreparedScene}
fn trace_open(log:&Path,message:&str){
    use std::io::Write;
    if let Ok(mut f)=fs::OpenOptions::new().create(true).append(true).open(log){let _=writeln!(f,"{message}");}
}
fn begin_open(w:&mut World,e:&mut Editor){
    if e.opening.is_some(){return;}
    let owner=file_dialog::owner(w);
    let assets=e.assets.clone();
    let initial=e.last_folder.clone();
    let dirty=e.dirty;
    let log=e.output.with_file_name("editor-open.log");
    e.drag=None;
    e.last_paint=None;
    e.status="Otwieranie mapy…".into();
    e.opening=Some(std::thread::spawn(move ||{
        let run=||->Result<Option<OpenedMap>>{
            trace_open(&log,"Otwórz WMP");
            if dirty&&!file_dialog::discard(owner){return Ok(None);}
            let Some(path)=file_dialog::choose(false,Some(&initial),owner)? else{return Ok(None)};
            trace_open(&log,&format!("Odczyt {}",path.display()));
            let doc=read_map(&path).map_err(|err|format!("{}: {err}",path.display()))?;
            trace_open(&log,"Przygotowanie widoku");
            let rendered=prepare(&assets,&doc.state,&name(&path)).map_err(|err|format!("{}: {err}",path.display()))?;
            Ok(Some(OpenedMap{path,doc,rendered}))
        };
        let result=run();
        match &result{
            Err(err)=>{
                trace_open(&log,&format!("Błąd: {err}"));
                let detail:String=err.to_string().chars().take(1200).collect();
                file_dialog::error(owner,&format!("Nie udało się otworzyć mapy.\n\n{detail}"));
            }
            Ok(None)=>trace_open(&log,"Anulowano"),
            Ok(Some(_))=>trace_open(&log,"Widok przygotowany"),
        }
        result
    }));
}
fn replace_document(w:&mut World,e:&mut Editor,doc:Workspace,stem:String,dirty:bool)->Result<()>{
    let rendered=prepare(&e.assets,&doc.state,&stem)?;
    install_document(w,e,doc,stem,dirty,rendered);
    Ok(())
}
fn install_document(w:&mut World,e:&mut Editor,doc:Workspace,stem:String,dirty:bool,rendered:scene::PreparedScene){
    e.drag=None;e.last_paint=None;e.hover_cell=None;e.popup=None;
    e.picking_spawn_area=false;e.spawn_area_start=None;e.picked_spawn_area=None;
    e.pan_drag=None;e.pan_mode=false;e.toolbar_hint=None;
    clear_clipboard(w,e);e.selected_trees.clear();
    e.edit=doc;e.stem=stem;e.dirty=dirty;e.selected=None;e.group.clear();e.marquee=None;e.brush=Brush::Select;
    e.center=start_center(&e.edit.state)-e.layout().offset();e.scale=1.;
    swap_scene(w,e,rendered);refresh_palette(e);e.page=Page::Objects;
}
fn writable_dir(e:&Editor,parent:&Path)->Result<()>{
    if fs::canonicalize(parent)?.starts_with(&e.source_root){return Err("Nie zapisujemy w oryginalnym Tzarze".into());}
    Ok(())
}
fn save_map(e:&Editor,dialog:bool,owner:isize)->Result<Option<PathBuf>>{
    writable_dir(e,e.output.parent().ok_or("Brak katalogu zapisu")?)?;
    fs::create_dir_all(&e.output)?;
    writable_dir(e,&e.output)?;
    let target=if dialog{
        let Some(p)=file_dialog::choose(true,Some(&e.output),owner)?else{return Ok(None)};
        p
    }else{
        (1..=9999).map(|i|e.output.join(format!("{}-OT-{i:04}.wmp",e.stem))).find(|p|!p.exists()).ok_or("Brak wolnej nazwy")?
    };
    if !target.extension().is_some_and(|s|s.eq_ignore_ascii_case("wmp")){return Err("Wymagane rozszerzenie .wmp".into());}
    writable_dir(e,target.parent().ok_or("Brak katalogu")?)?;
    e.edit.save_as(&target)?;Ok(Some(target))
}
fn race(n:u8)->&'static str{match n{1=>"Europa",2=>"Arabowie",3=>"Azja",4=>"Słowianie",_=>world::mod_objects::active().nations.get(&n).map_or("Nieznana",|nation|nation.label.as_str())}}
fn next_nation(n:u8)->u8{
    let ns=world::editor_catalog::selectable_nations();
    ns.iter().position(|&x|x==n).and_then(|i|ns.get((i+1)%ns.len())).copied().unwrap_or(1)
}
fn player(w:&mut World,e:&mut Editor,change:PlayerEdit){let owner=e.owner;apply(w,e,Edit::Player{owner,change});}
fn step_u8(v:u8,d:i8,max:u8)->u8{(v as i32+d as i32).rem_euclid(max as i32+1)as u8}
fn menu_items(i:u8)->Vec<(&'static str,Action)>{
    match i{
            0=>vec![("Nowa...\tCtrl+N",Action::New),("Otwórz...\tCtrl+O",Action::Open),("Zapisz\tCtrl+S",Action::Save),("Zapisz jako...",Action::SaveAs),("Edytor kampanii...",Action::CampaignEditor)],
            1=>vec![("Cofnij\tCtrl+Z",Action::Undo),("Ponów\tCtrl+Y",Action::Redo),("Zaznaczanie\tEsc",Action::Select),("Usuń\tDel",Action::Delete),("Kopiuj\tCtrl+C",Action::Copy),("Wklej\tCtrl+V",Action::Paste),("Powiel\tCtrl+D",Action::DuplicateSelection),("Lokacja początkowa",Action::Brush(Brush::Start)),("Obróć w lewo",Action::RotateLeft),("Obróć w prawo\tR",Action::Rotate),("Właściwości obiektu",Action::Properties),("Nazwa i portrety...",Action::ObjectIdentity),("Importuj portret 48×48...",Action::ImportPortrait(48)),("Importuj portret 96×96...",Action::ImportPortrait(96)),("Poziom początkowy...",Action::UnitLevel),("Bohater kampanii...",Action::CampaignCarry),("Ekwipunek startowy...",Action::InitialInventory),("Właściwości wyposażenia...",Action::Equipment)],
            2=>vec![("Pasek narzędzi",Action::ToggleToolbar),("Pasek graczy",Action::TogglePlayers),("Pasek pędzli",Action::ToggleBrushes),("Katalog obiektów",Action::ToggleWorkspace),("Katalog po lewej",Action::DockWorkspace(false)),("Katalog po prawej",Action::DockWorkspace(true)),("Pasek stanu",Action::ToggleStatus),("Lokalizator obiektów",Action::Page(Page::Locator)),("Przesuwanie mapy\tM",Action::Pan),("Mini-Mapa",Action::Mini),("Cała mapa\tHome",Action::Fit),("Teren",Action::Tab(0)),("Budynki",Action::Tab(2)),("Jednostki",Action::Tab(1)),("Przedmioty",Action::Tab(3))],
            3=>vec![("Królestwa – ogólne...",Action::Page(Page::Players)),("Królestwa – surowce...",Action::KingdomResources),("Królestwa – technologie...",Action::KingdomTechnology),("Królestwa – AI...",Action::KingdomAi),("Królestwa – dyplomacja...",Action::InitialDiplomacy),("Ustawienia scenariusza...",Action::ScenarioSettings),("Nowa rozmowa postaci...",Action::CreateConversation),("Edytuj rozmowę / odpowiedzi...",Action::EditConversation),("Importuj zasób narracji...",Action::ImportStoryAsset),("Nowy wyzwalacz...",Action::CreateTrigger),("Dodaj akcję do wyzwalacza...",Action::AppendTriggerAction),("Kolejność / usuń akcję...",Action::EditTriggerStep),("Edytuj komunikat wyzwalacza...",Action::EditTriggerMessage),("Edytuj czas wyzwalacza...",Action::EditTriggerTimer),("Zaznacz obszar wyzwalacza...",Action::PickSpawnArea),("Edytuj posiłki...",Action::EditTriggerSpawn),("Usuń wyzwalacz...",Action::RemoveTrigger),("Zdarzenia, akcje i reguły – podgląd...",Action::ScriptInspector),("Nowa mapa...",Action::New)],
            _=>vec![("Sterowanie",Action::Help)],
    }
}
fn ai_catalogue(assets:&retzar::assets::GameAssets,catalog:&retzar::gameplay::Catalog)->Vec<(String,String)>{
    use world::editor_catalog::ai_settings::valid_script;
    let mut items=std::collections::BTreeMap::new();
    let ini=retzar::assets::Ini::parse(&assets.get("DATA/AI/AI.INI").unwrap_or_default());
    for (label,file) in ini.entries("scripts"){
        let normalized=file.replace('\\',"/");
        let leaf=normalized.rsplit('/').next().unwrap_or("").trim();
        if valid_script(leaf)&&!leaf.is_empty()&&catalog.ai.compile(leaf).is_ok(){
            items.insert(leaf.to_ascii_lowercase(),(leaf.to_owned(),format!("{label} [{leaf}]")));
        }
    }
    for file in catalog.ai.files(){
        let normalized=file.replace('\\',"/");
        if !normalized.to_ascii_lowercase().starts_with("data/ai/"){continue;}
        let leaf=&normalized[8..];
        if valid_script(leaf)&&!leaf.is_empty()&&catalog.ai.compile(leaf).is_ok(){
            items.entry(leaf.to_ascii_lowercase()).or_insert_with(||(leaf.to_owned(),leaf.to_owned()));
        }
    }
    std::iter::once((String::new(),"Domyślny skrypt gry".into())).chain(items.into_values()).collect()
}
fn technology_catalogue(e:&Editor)->Result<[Vec<(String,String)>;5]>{
    use world::editor_catalog::technology::valid_name;
    let catalog=retzar::gameplay::Catalog::load(&e.assets)?;
    let mut names:[std::collections::BTreeMap<String,String>;5]=std::array::from_fn(|_|std::collections::BTreeMap::new());
    // The palette is already populated from the active game registry and
    // resources, including installed mod classes. Save native names only.
    for (_,class,label) in &e.palette{
        let Some(&key)=world::CLASSES.get(*class)else{continue;};
        let key=key.trim().to_ascii_lowercase();
        if valid_name(&key){
            let category=usize::from(world::class::is_unit(*class));
            names[category].entry(key.clone()).or_insert_with(||format!("{label} [{key}]"));
        }
    }
    for key in catalog.technologies.section_names().filter(|n|valid_name(n)){
        names[2].entry(key.to_owned()).or_insert_with(||key.to_owned());
        names[4].entry(key.to_owned()).or_insert_with(||key.to_owned());
    }
    let upgrades=retzar::assets::Ini::parse(&e.assets.get("DATA/UPGRADES.INI")?);
    for key in upgrades.section_names().filter(|n|valid_name(n)){
        names[3].entry(key.to_owned()).or_insert_with(||key.to_owned());
    }
    // Include actual native order targets, not guessed translated names.
    for order in catalog.orders.section_names(){
        let action=catalog.action(order);
        let kind=action.split_whitespace().next().unwrap_or("");
        let key=catalog.class_name(order);
        if !valid_name(&key){continue;}
        if kind=="technology"{
            names[2].entry(key.clone()).or_insert_with(||key.clone());
            names[4].entry(key.clone()).or_insert_with(||key.clone());
        }else if kind=="upgrade"{
            names[3].entry(key.clone()).or_insert(key);
        }
    }
    Ok(names.map(|m|m.into_iter().collect()))
}
fn checked(e:&Editor,a:Action)->bool{match a{
    Action::ToggleToolbar=>e.show_toolbar,Action::TogglePlayers=>e.show_players,Action::ToggleBrushes=>e.show_brushes,
    Action::ToggleWorkspace=>e.show_workspace,Action::DockWorkspace(right)=>e.show_workspace&&e.workspace_right==right,Action::ToggleStatus=>e.show_status,Action::Mini=>e.show_minimap,
    Action::Pan=>e.pan_mode,_=>false,
}}
fn act(w:&mut World,e:&mut Editor,a:Action,size:Vec2){
    let before=e.layout();
    e.marquee=None;
    if e.picking_spawn_area&&!matches!(a,Action::PickSpawnArea){
        e.picking_spawn_area=false;e.spawn_area_start=None;e.status="Anulowano wybór obszaru posiłków.".into();
    }
    if matches!(a,Action::Select)&&e.picked_spawn_area.take().is_some(){
        e.status="Wyczyszczono obszar posiłków.".into();
    }
    if matches!(a,Action::New|Action::Open|Action::Select|Action::Tab(_)|Action::Brush(_)|Action::Locate(_)|Action::Undo|Action::Redo|Action::Pan|Action::Blank){e.group.clear();e.selected_trees.clear();}
    if !matches!(a,Action::Menu(_)){e.popup=None;}
    if matches!(a,Action::Open|Action::New|Action::Page(_)|Action::Tab(_)|Action::Brush(_)|Action::Select|Action::Copy|Action::Paste|Action::DuplicateSelection|Action::Delete|Action::Tree(_)|Action::Cliff(_)|Action::TreePick(_)|Action::CliffPick(_)|Action::Properties|Action::ObjectIdentity|Action::UnitLevel|Action::CampaignCarry|Action::InitialInventory|Action::Equipment|Action::ImportPortrait(_)){
        e.pan_mode=false;e.pan_drag=None;
    }
    if e.brush==Brush::Paste&&matches!(a,Action::New|Action::Open|Action::Select|Action::Delete|Action::Copy|Action::DuplicateSelection|Action::Undo|Action::Redo|Action::Pan|Action::Brush(_)|Action::Page(_)|Action::Tab(_)|Action::Properties|Action::ObjectIdentity|Action::UnitLevel|Action::CampaignCarry|Action::InitialInventory|Action::Equipment|Action::ImportPortrait(_)|Action::CampaignEditor|Action::PickSpawnArea){
        e.brush=Brush::Select;hide_paste_preview(w,e);e.status="Anulowano wstawianie; schowek zachowany.".into();
    }
    match a{
        Action::Pan=>{
            e.pan_mode=!e.pan_mode;e.pan_drag=None;e.drag=None;e.last_paint=None;
            if e.pan_mode{e.brush=Brush::Select;e.status="Przesuwanie mapy: przytrzymaj LPM i przeciągnij. Esc: zakończ.".into();}
            else{e.status="Zaznaczanie obiektów".into();}
        }
        Action::Open=>begin_open(w,e),
        Action::CampaignEditor=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<()>{fs::create_dir_all(&e.campaign_folder)?;native_dialog::campaign_editor(owner,&e.campaign_folder)})();
            match result{
                Ok(())=>e.status="Zamknięto edytor kampanii; mapa bez zmian.".into(),
                Err(err)=>{e.status=format!("Edytor kampanii: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::New=>{
            let owner=file_dialog::owner(w);
            match native_dialog::new_map(owner,&newmap::SIZES,&e.biomes,e.size_index,e.biome_index){
                native_dialog::Dialog::Accepted((size_index,biome_index))=>{
                    if size_index<newmap::SIZES.len()&&biome_index<e.biomes.len(){
                        e.size_index=size_index;e.biome_index=biome_index;
                        act(w,e,Action::Create,size);
                    }
                }
                native_dialog::Dialog::Unavailable=>{e.page=Page::New;e.brush=Brush::Select;}
                native_dialog::Dialog::Cancelled=>{}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::KingdomAi=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active).map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
                let player=match native_dialog::choose_ai_player(owner,&players){
                    native_dialog::Dialog::Accepted(player)=>player,native_dialog::Dialog::Cancelled=>return Ok(None),
                    _=>return Err("Brak dostępnych graczy lub natywnego okna".into()),
                };
                let old=e.edit.ai_settings(player)?;
                let catalog=retzar::gameplay::Catalog::load(&e.assets)?;
                let scripts=ai_catalogue(&e.assets,&catalog);
                match native_dialog::ai_settings(owner,player,&old,&scripts){
                    native_dialog::Dialog::Accepted(value) if value!=old=>{
                        if value.computer{
                            let rules=&e.edit.state.mission.game_rules;
                            let name=if value.script.is_empty(){
                                if rules.game_type==1&&rules.resource_level==2{"data/ai/dm.ais"}else{"data/ai/random.ais"}
                            }else{value.script.as_str()};
                            catalog.ai.compile(name).map_err(|err|format!("Nieprawidłowy skrypt AI: {err:?}"))?;
                        }
                        let next=e.edit.propose_ai(player,&value)?;
                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                        Ok(Some((next,rendered)))
                    }
                    native_dialog::Dialog::Unavailable=>Err("Natywne okno AI niedostępne".into()),
                    _=>Ok(None),
                }
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono konfigurację AI królestwa.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono zmiany AI: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::KingdomTechnology=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                let lists=e.edit.technology_lists()?;
                let catalogue=technology_catalogue(e)?;
                let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active).map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
                match native_dialog::technology_dialog(owner,&players,&catalogue,&lists){
                    native_dialog::Dialog::Accepted((player,next_lists)) if next_lists!=lists=>{
                        let next=e.edit.propose_technology(player,&next_lists)?;
                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                        Ok(Some((next,rendered)))
                    }
                    native_dialog::Dialog::Unavailable=>Err("Brak dostępnych technologii lub natywnego okna".into()),
                    _=>Ok(None),
                }
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono listy technologii królestwa.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono zmiany technologii: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::InitialDiplomacy=>{
            let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8).filter(|(_,k)|k.active).map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
            let owner=file_dialog::owner(w);
            match e.edit.initial_diplomacy(){
                Ok(matrix)=>match native_dialog::initial_diplomacy(owner,&players,&matrix){
                    native_dialog::Dialog::Accepted(value)=>{
                        let result=(||->Result<_>{
                            let next=e.edit.propose_initial_diplomacy(value)?;
                            let rendered=prepare(&e.assets,&next,&e.stem)?;
                            Ok((next,rendered))
                        })();
                        match result{
                            Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono dyplomację początkową.".into();}
                            Err(err)=>{e.status=format!("Odrzucono zmianę: {err}");file_dialog::error(owner,&e.status);}
                        }
                    }
                    native_dialog::Dialog::Cancelled=>{},
                    _=>{e.status="Potrzebne dwa aktywne królestwa i natywne okno.".into();file_dialog::error(owner,&e.status);}
                },
                Err(err)=>{e.status=format!("Dyplomacja niedostępna: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::ScenarioSettings=>{
            match e.edit.scenario_settings(){
                Ok(settings)=>match native_dialog::scenario_settings(file_dialog::owner(w),settings){
                    native_dialog::Dialog::Accepted(value) if value!=settings=>{
                        let result=(||->Result<_>{
                            let next=e.edit.propose_scenario_settings(value)?;
                            let rendered=prepare(&e.assets,&next,&e.stem)?;
                            Ok((next,rendered))
                        })();
                        match result{
                            Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono ustawienia scenariusza.".into();}
                            Err(err)=>{e.status=format!("Odrzucono ustawienia: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                        }
                    }
                    native_dialog::Dialog::Unavailable=>e.status="Natywne okno ustawień scenariusza niedostępne".into(),
                    _=>{}
                },
                Err(err)=>e.status=format!("Nie można odczytać ustawień: {err}"),
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::PickSpawnArea=>{
            e.picking_spawn_area=true;e.spawn_area_start=None;e.picked_spawn_area=None;e.pan_mode=false;e.pan_drag=None;
            e.drag=None;e.last_paint=None;e.resize_workspace=false;e.brush=Brush::Select;
            e.page=if e.category==0{Page::Terrain}else{Page::Objects};
            e.status="Obszar wyzwalacza: przeciągnij LPM od narożnika do narożnika. Esc lub PPM: anuluj.".into();
        }
        Action::CreateTrigger|Action::AppendTriggerAction=>{
            let chain=if matches!(a,Action::AppendTriggerAction){
                match e.edit.trigger_chain_choices(){
                    Ok(choices) if !choices.is_empty()=>match native_dialog::choose_trigger_chain(file_dialog::owner(w),&choices){native_dialog::Dialog::Accepted(name)=>Some(name),_=>return},
                    Ok(_)=>{e.status="Brak reguł, do których można dodać akcję".into();file_dialog::error(file_dialog::owner(w),&e.status);e.ui_dirty=true;return;},
                    Err(err)=>{e.status=format!("Rozbudowa reguły niedostępna: {err}");file_dialog::error(file_dialog::owner(w),&e.status);e.ui_dirty=true;return;}
                }
            }else{None};
            let selected=if e.group.len()>1{None}else{e.selected.filter(|&id|{
                let mut found=e.edit.state.mission.objects.iter().filter(|o|o.id==id);
                found.next().is_some_and(|o|o.selectable()&&o.health>0)&&found.next().is_none()
            })};
            let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8)
                .filter(|(_,k)|k.active).map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
            let units=e.palette.iter().filter(|(_,class,_)|world::class::is_unit(*class))
                .filter_map(|(nation,class,label)|u16::try_from(*class).ok().map(|id|(*nation,id,format!("{}: {label}",race(*nation))))).collect::<Vec<_>>();
            let picked=e.picked_spawn_area.take();
            let selected_unit=selected.is_some_and(|id|e.edit.state.mission.objects.iter().any(|o|o.id==id&&world::class::is_unit(o.class)));
            let group=if e.group.len()>1&&e.group.len()<=world::editor_catalog::triggers::MAX_AREA_UNITS&&e.group.iter().all(|&id|{
                let mut found=e.edit.state.mission.objects.iter().filter(|o|o.id==id);
                found.next().is_some_and(|o|o.selectable()&&o.health>0&&world::class::is_unit(o.class))&&found.next().is_none()
            }){e.group.clone()}else{vec![]};
            let candidates=if e.group.len()>1{e.group.clone()}else{selected.into_iter().collect::<Vec<_>>()};
            let ownership_ids=if candidates.len()<=world::editor_catalog::triggers::MAX_AREA_UNITS&&candidates.iter().all(|&id|{
                let mut found=e.edit.state.mission.objects.iter().filter(|o|o.id==id);
                found.next().is_some_and(|o|o.selectable()&&o.health>0&&(world::class::is_unit(o.class)||o.building()))&&found.next().is_none()
            }){candidates}else{vec![]};
            let mut target_counts=std::collections::BTreeMap::new();
            for o in &e.edit.state.mission.objects{*target_counts.entry(o.id).or_insert(0usize)+=1;}
            let targets=e.edit.state.mission.objects.iter().filter(|o|o.id!=0&&o.selectable()&&o.health>0&&(world::class::is_unit(o.class)||o.building())&&target_counts.get(&o.id)==Some(&1))
                .map(|o|(o.id,format!("#{} – {} – G{}",o.id,world::CLASSES.get(o.class).copied().unwrap_or("?"),o.owner))).collect::<Vec<_>>();
            let quests=e.edit.trigger_quest_choices().unwrap_or_default();
            let conversations=e.edit.state.mission.conversations.iter().map(|c|c.name.clone()).collect::<Vec<_>>();
            let media=e.edit.story_assets().unwrap_or_else(|_|std::array::from_fn(|_|vec![String::new()]));
            match native_dialog::create_trigger(file_dialog::owner(w),selected,&players,&units,e.edit.state.grid.side as u16,picked,selected_unit,&group,&ownership_ids,&targets,&quests,chain.is_some(),&conversations,&media){
                native_dialog::Dialog::Accepted(trigger)=>{
                    let result=(||->Result<_>{
                        let next=if let Some(rule)=&chain{e.edit.propose_append_trigger_action(rule,&trigger.action)?}else{e.edit.propose_trigger(&trigger)?};
                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                        Ok((next,rendered))
                    })();
                    match result{
                        Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status=if chain.is_some(){"Dodano kolejną akcję do reguły WMP.".into()}else{"Dodano natywny wyzwalacz WMP. Możesz go sprawdzić w podglądzie.".into()};}
                        Err(err)=>{e.status=format!("Odrzucono wyzwalacz: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                    }
                }
                native_dialog::Dialog::Unavailable=>e.status="Natywne okno tworzenia wyzwalacza niedostępne".into(),
                native_dialog::Dialog::Cancelled=>{}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::EditTriggerStep=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                let choices=e.edit.trigger_steps()?;
                if choices.is_empty(){return Err("Brak wyzwalaczy wieloakcyjnych".into());}
                match native_dialog::edit_trigger_step(owner,&choices){
                    native_dialog::Dialog::Accepted((rule,name,edit))=>{
                        let next=e.edit.propose_trigger_step(&rule,&name,edit)?;
                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                        Ok(Some((next,rendered)))
                    }
                    native_dialog::Dialog::Cancelled=>Ok(None),
                    _=>Err("Natywne okno edycji akcji niedostępne".into()),
                }
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono sekwencję wyzwalacza; Ctrl+Z cofa zmianę.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono edycję akcji: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::EditTriggerMessage=>{
            match e.edit.editable_trigger_messages(){
                Ok(choices) if choices.is_empty()=>{e.status="Brak obsługiwanych komunikatów OpenTzara.".into();file_dialog::error(file_dialog::owner(w),&e.status);}
                Ok(choices)=>match native_dialog::edit_trigger_message(file_dialog::owner(w),&choices){
                    native_dialog::Dialog::Accepted((name,message))=>{
                        if !choices.iter().any(|(n,m)|n==&name&&m==&message){
                        let result=(||->Result<_>{
                            let next=e.edit.propose_trigger_message(&name,&message)?;
                            let rendered=prepare(&e.assets,&next,&e.stem)?;
                            Ok((next,rendered))
                        })();
                        match result{
                            Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono komunikat wyzwalacza.".into();}
                            Err(err)=>{e.status=format!("Odrzucono edycję komunikatu: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                        }
                        }
                    }
                    native_dialog::Dialog::Unavailable=>e.status="Okno edycji komunikatu niedostępne".into(),
                    native_dialog::Dialog::Cancelled=>{}
                },
                Err(err)=>{e.status=format!("Nie można odczytać komunikatów: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::EditTriggerTimer=>{
            match e.edit.editable_trigger_timers(){
                Ok(choices) if choices.is_empty()=>{e.status="Brak wyzwalaczy czasowych.".into();file_dialog::error(file_dialog::owner(w),&e.status);}
                Ok(choices)=>match native_dialog::edit_trigger_timer(file_dialog::owner(w),&choices){
                    native_dialog::Dialog::Accepted((name,seconds))=>{
                        if !choices.iter().any(|(n,s)|n==&name&&*s==seconds){
                            let result=(||->Result<_>{
                                let next=e.edit.propose_trigger_timer(&name,seconds)?;
                                let rendered=prepare(&e.assets,&next,&e.stem)?;
                                Ok((next,rendered))
                            })();
                            match result{
                                Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono czas wyzwalacza.".into();}
                                Err(err)=>{e.status=format!("Odrzucono edycję czasu: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                            }
                        }
                    }
                    native_dialog::Dialog::Unavailable=>e.status="Okno edycji czasu niedostępne".into(),
                    native_dialog::Dialog::Cancelled=>{}
                },
                Err(err)=>{e.status=format!("Nie można odczytać wyzwalaczy czasowych: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::EditTriggerSpawn=>{
            let players=e.edit.state.mission.kingdoms.iter().enumerate().take(8)
                .filter(|(_,k)|k.active).map(|(i,k)|((i+1)as u8,k.name.clone())).collect::<Vec<_>>();
            let units=e.palette.iter().filter(|(_,class,_)|world::class::is_unit(*class))
                .filter_map(|(nation,class,label)|u16::try_from(*class).ok().map(|id|(*nation,id,format!("{}: {label}",race(*nation))))).collect::<Vec<_>>();
            let picked=e.picked_spawn_area.take();
            match e.edit.editable_trigger_spawns(){
                Ok(choices) if choices.is_empty()=>{e.status="Brak posiłków do edycji.".into();file_dialog::error(file_dialog::owner(w),&e.status);}
                Ok(choices)=>match native_dialog::edit_trigger_spawn(file_dialog::owner(w),&choices,&players,&units,e.edit.state.grid.side as u16,picked){
                    native_dialog::Dialog::Accepted((name,action))=>{
                        if !choices.iter().any(|(n,a)|n==&name&&a==&action){
                            let result=(||->Result<_>{
                                let next=e.edit.propose_trigger_spawn(&name,&action)?;
                                let rendered=prepare(&e.assets,&next,&e.stem)?;
                                Ok((next,rendered))
                            })();
                            match result{
                                Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono posiłki; warunek pozostał bez zmian.".into();}
                                Err(err)=>{e.status=format!("Odrzucono edycję posiłków: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                            }
                        }
                    }
                    native_dialog::Dialog::Unavailable=>{e.status="Nie można edytować posiłków: brak dostępnej klasy, nacji, królestwa lub okna.".into();file_dialog::error(file_dialog::owner(w),&e.status);}
                    native_dialog::Dialog::Cancelled=>{}
                },
                Err(err)=>{e.status=format!("Nie można odczytać posiłków: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::RemoveTrigger=>{
            match e.edit.removable_triggers(){
                Ok(choices) if choices.is_empty()=>{e.status="Brak wyzwalaczy do usunięcia.".into();file_dialog::error(file_dialog::owner(w),&e.status);}
                Ok(choices)=>match native_dialog::remove_trigger(file_dialog::owner(w),&choices){
                    native_dialog::Dialog::Accepted(name)=>{
                        let result=(||->Result<_>{
                            let next=e.edit.propose_remove_trigger(&name)?;
                            let rendered=prepare(&e.assets,&next,&e.stem)?;
                            Ok((next,rendered))
                        })();
                        match result{
                            Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Usunięto wyzwalacz; Ctrl+Z przywraca zmianę.".into();}
                            Err(err)=>{e.status=format!("Odrzucono usunięcie: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                        }
                    }
                    native_dialog::Dialog::Unavailable=>e.status="Okno usuwania wyzwalacza niedostępne".into(),
                    native_dialog::Dialog::Cancelled=>{}
                },
                Err(err)=>{e.status=format!("Usuwanie zablokowane: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::ImportStoryAsset=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                let path=std::thread::spawn(move||file_dialog::choose_story_asset(None,owner)).join().map_err(|_|std::io::Error::other("Błąd okna wyboru zasobu"))??;
                let Some(path)=path else{return Ok(None);};
                if fs::metadata(&path)?.len()>8*1024*1024{return Err("Plik przekracza 8 MB".into());}
                let ext=path.extension().and_then(|e|e.to_str()).ok_or("Brak rozszerzenia")?.to_owned();
                let next=e.edit.propose_story_asset(&ext,fs::read(path)?)?;
                let rendered=prepare(&e.assets,&next,&e.stem)?;
                Ok(Some((next,rendered)))
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zaimportowano zasób narracji; wybierz go w akcji wyzwalacza.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono import: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::EditConversation=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                let speakers=e.edit.state.mission.objects.iter().filter(|o|o.id!=0&&o.selectable()&&world::class::is_unit(o.class))
                    .map(|o|(o.id,format!("#{}: {}",o.id,if o.name.is_empty(){world::CLASSES.get(o.class).copied().unwrap_or("?")}else{o.name.as_str()}))).collect::<Vec<_>>();
                match native_dialog::edit_conversation(owner,&e.edit.state.mission.conversations,&speakers){
                    native_dialog::Dialog::Accepted((name,index,change))=>{
                        let next=e.edit.propose_dialogue_edit(&name,index,&change)?;
                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                        Ok(Some((next,rendered)))
                    }
                    native_dialog::Dialog::Cancelled=>Ok(None),
                    _=>Err("Brak dostępnej rozmowy lub nieprawidłowa zmiana".into()),
                }
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono rozmowę. Ctrl+Z cofa zmianę.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono edycję rozmowy: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::CreateConversation=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                let speakers=e.edit.state.mission.objects.iter().filter(|o|o.id!=0&&o.selectable()&&world::class::is_unit(o.class))
                    .map(|o|(o.id,format!("#{}: {}",o.id,if o.name.is_empty(){world::CLASSES.get(o.class).copied().unwrap_or("?")}else{o.name.as_str()}))).collect::<Vec<_>>();
                match native_dialog::create_conversation(owner,&speakers){
                    native_dialog::Dialog::Accepted((name,lines))=>{
                        let next=e.edit.propose_conversation(&name,&lines)?;
                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                        Ok(Some((next,rendered)))
                    }
                    native_dialog::Dialog::Cancelled=>Ok(None),
                    _=>Err("Wymagane co najmniej dwie jednostki i poprawna treść rozmowy".into()),
                }
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Dodano rozmowę. Uruchom ją akcją wyzwalacza.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono rozmowę: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::ScriptInspector=>{
            match e.edit.scenario_report(){
                Ok(report)=>{
                    if !native_dialog::script_inspector(file_dialog::owner(w),&report){
                        e.status="Natywne okno podglądu skryptu niedostępne".into();
                    }
                }
                Err(err)=>{e.status=format!("Nie można odczytać skryptu: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::KingdomResources=>{
            if e.edit.state.mission.kingdoms.len()==8{
                let values=std::array::from_fn(|i|e.edit.state.mission.kingdoms[i].resources);
                match native_dialog::resources(file_dialog::owner(w),&values){
                    native_dialog::Dialog::Accepted(rows) if rows!=values=>{
                        let result=(||->Result<_>{
                            let next=e.edit.propose_resources(rows)?;
                            let rendered=prepare(&e.assets,&next,&e.stem)?;
                            Ok((next,rendered))
                        })();
                        match result{
                            Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono surowce królestw (jedna operacja).".into();}
                            Err(err)=>{e.status=format!("Odrzucono zmiany surowców: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                        }
                    }
                    native_dialog::Dialog::Unavailable=>{e.page=Page::Players;e.status="Natywne okno niedostępne – użyj dotychczasowych ustawień.".into();}
                    _=>{}
                }
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::Menu(i)=>{
            let items=menu_items(i);
            let labels=items.iter().map(|(label,a)|(*label,checked(e,*a))).collect::<Vec<_>>();
            if let Some(choice)=native_menu::choose(file_dialog::owner(w),&labels){
                e.popup=None;
                if let Some(index)=choice{act(w,e,items[index].1,size);}
                e.ui_dirty=true;
                // The native menu consumes the button release.
                w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
                return;
            }
            e.popup=if e.popup==Some(i){None}else{Some(i)};
        }
        Action::ToggleToolbar=>e.show_toolbar=!e.show_toolbar,
        Action::TogglePlayers=>e.show_players=!e.show_players,
        Action::ToggleBrushes=>e.show_brushes=!e.show_brushes,
        Action::ToggleWorkspace=>e.show_workspace=!e.show_workspace,
        Action::DockWorkspace(right)=>{e.workspace_right=right;e.show_workspace=true;}
        Action::ToggleStatus=>e.show_status=!e.show_status,
        Action::LocatorPage(d)=>e.locator_offset=(e.locator_offset as i64+d as i64*14).max(0)as usize,
        Action::Locate(id)=>{
            let mut found=e.edit.state.mission.objects.iter().filter(|o|o.id==id);
            if let Some(o)=found.next(){
                if o.selectable()&&found.next().is_none(){
                    e.center=Vec2::new(o.x as f32*32.+16.,-(o.y as f32*32.+16.))-e.layout().offset()*e.scale;
                    e.selected=Some(id);e.brush=Brush::Select;
                    e.page=if e.category==0{Page::Terrain}else{Page::Objects};
                }
            }
        }
        Action::Tab(i)=>{e.category=i;e.page=if i==0{Page::Terrain}else{Page::Objects};e.brush=Brush::Select;e.scroll=0;}
        Action::OwnerPick(n)=>{e.owner=n;e.status=format!("Gracz {n} | Nacja obiektu wybierana z drzewa");}
        Action::Group(n)=>{if let Some(v)=e.expanded.get_mut(n as usize){*v=!*v;}}
        Action::TerrainGroup(n)=>{if let Some(v)=e.terrain_groups.get_mut(n as usize){*v=!*v;}}
        Action::Mini=>{e.show_minimap=!e.show_minimap;}
        Action::CloseDialog=>{e.page=if e.category==0{Page::Terrain}else{Page::Objects};}
        Action::RadiusSet(r)=>{e.radius=r;}
        Action::ObjectIdentity|Action::UnitLevel|Action::CampaignCarry|Action::InitialInventory|Action::Equipment|Action::ImportPortrait(_)=>{
            let owner=file_dialog::owner(w);
            let result=(||->Result<_>{
                if e.group.len()>1{return Err("Wskaż jeden obiekt".into());}
                let id=e.selected.ok_or("Wskaż jeden obiekt")?;
                let next=if let Action::ImportPortrait(size)=a{
                    e.edit.object_identity(id)?;
                    let folder=e.last_folder.clone();
                    let path=std::thread::spawn(move||file_dialog::choose_portrait(Some(&folder),owner)).join().map_err(|_|std::io::Error::other("Błąd okna wyboru portretu"))??;
                    let Some(path)=path else{return Ok(None);};
                    if !path.extension().is_some_and(|ext|ext.eq_ignore_ascii_case("bmp"))||fs::metadata(&path)?.len()>1024*1024{return Err("Wymagany plik BMP do 1 MB".into());}
                    e.edit.propose_import_portrait(id,size,fs::read(path)?)?
                }else if matches!(a,Action::ObjectIdentity){
                    let old=e.edit.object_identity(id)?;
                    let small=e.edit.portrait_choices(48)?;let large=e.edit.portrait_choices(96)?;
                    match native_dialog::object_identity(owner,id,&old,small,large){
                        native_dialog::Dialog::Accepted(value) if value!=old=>e.edit.propose_identity(id,&value)?,
                        native_dialog::Dialog::Unavailable=>return Err("Natywne okno opisu niedostępne".into()),
                        _=>return Ok(None),
                    }
                }else if matches!(a,Action::InitialInventory){
                    let m=&e.edit.state.mission;
                    let unit=m.objects.iter().find(|o|o.id==id&&o.selectable()&&world::class::is_unit(o.class)&&(1..=8).contains(&o.owner)).ok_or("Wskaż jednostkę gracza")?;
                    let scene=e.opened.as_ref().ok_or("Brak sceny")?;
                    let catalog=retzar::gameplay::Catalog::load(&e.assets)?;
                    let mut pairs=m.initial_inventory.clone();
                    let mut assigned=Vec::new();let mut available=Vec::new();
                    for item in m.objects.iter().filter(|o|world::editor_catalog::inventory::item(o)){
                        let label=format!("#{}: {} – {}",item.id,item.class_name(),item.custom_image);
                        if pairs.contains(&[unit.id,item.id]){assigned.push((item.id,label));continue;}
                        if pairs.iter().any(|pair|pair[1]==item.id){continue;}
                        pairs.push([unit.id,item.id]);
                        if retzar::gameplay::validate_initial_inventory(m,&scene.library,&catalog,&pairs).is_ok(){available.push((item.id,label));}
                        pairs.pop();
                    }
                    if assigned.is_empty()&&available.is_empty(){return Err("Brak zgodnych wolnych przedmiotów lub miejsca. Umieść przedmioty na mapie.".into());}
                    match native_dialog::initial_inventory(owner,id,&assigned,&available){
                        native_dialog::Dialog::Accepted((item,true))=>pairs.push([id,item]),
                        native_dialog::Dialog::Accepted((item,false))=>pairs.retain(|pair|pair!=&[id,item]),
                        native_dialog::Dialog::Cancelled=>return Ok(None),
                        _=>return Err("Natywne okno wyposażenia niedostępne".into()),
                    }
                    e.edit.propose_initial_inventory(&pairs,&scene.library,&catalog)?
                }else if matches!(a,Action::CampaignCarry){
                    let old=e.edit.campaign_carry(id)?;
                    match native_dialog::campaign_carry(owner,id,old){
                        native_dialog::Dialog::Accepted(value) if value!=old=>e.edit.propose_campaign_carry(id,value)?,
                        native_dialog::Dialog::Unavailable=>return Err("Natywne okno bohatera niedostępne".into()),
                        _=>return Ok(None),
                    }
                }else if matches!(a,Action::Equipment){
                    let old=e.edit.equipment(id)?;
                    match native_dialog::equipment(owner,id,old){
                        native_dialog::Dialog::Accepted(value) if value!=old=>e.edit.propose_equipment(id,value)?,
                        native_dialog::Dialog::Unavailable=>return Err("Natywne okno wyposażenia niedostępne".into()),
                        _=>return Ok(None),
                    }
                }else{
                    let old=e.edit.unit_level(id)?;
                    match native_dialog::unit_level(owner,id,old){
                        native_dialog::Dialog::Accepted(value) if value!=old=>e.edit.propose_unit_level(id,value)?,
                        native_dialog::Dialog::Unavailable=>return Err("Natywne okno poziomu niedostępne".into()),
                        _=>return Ok(None),
                    }
                };
                let rendered=prepare(&e.assets,&next,&e.stem)?;
                Ok(Some((next,rendered)))
            })();
            match result{
                Ok(Some((next,rendered)))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zapisano właściwości obiektu.".into();}
                Ok(None)=>{},
                Err(err)=>{e.status=format!("Odrzucono właściwości: {err}");file_dialog::error(owner,&e.status);}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::Properties=>{
            if e.group.len()>1{e.status="Wybierz jeden obiekt, aby edytować jego właściwości".into();e.ui_dirty=true;return;}
            let mut handled=false;
            if let Some(id)=e.selected{
                if let Ok(stats)=e.edit.object_stats(id){
                    if let Some(o)=e.edit.state.mission.objects.iter().find(|o|o.id==id){
                        let player=o.owner;let label=e.opened.as_ref().map(|s|s.library.class_label(o)).unwrap_or_else(||format!("Klasa {}",o.class));
                        match native_dialog::object_stats(file_dialog::owner(w),&label,id,player,stats){
                            native_dialog::Dialog::Accepted(value)=>{
                                handled=true;
                                if value!=stats{
                                    let result=(||->Result<_>{
                                        let next=e.edit.propose_object_stats(id,value)?;
                                        let rendered=prepare(&e.assets,&next,&e.stem)?;
                                        Ok((next,rendered))
                                    })();
                                    match result{
                                        Ok((next,rendered))=>{e.edit.commit(next);swap_scene(w,e,rendered);e.dirty=true;e.status="Zmieniono właściwości obiektu.".into();}
                                        Err(err)=>{e.status=format!("Odrzucono właściwości: {err}");file_dialog::error(file_dialog::owner(w),&e.status);}
                                    }
                                }
                            }
                            native_dialog::Dialog::Cancelled=>handled=true,
                            native_dialog::Dialog::Unavailable=>{}
                        }
                    }
                }
            }
            if !handled{e.page=Page::Properties;}
            w.resource_mut::<ButtonInput<MouseButton>>().reset(MouseButton::Left);
        }
        Action::Help=>{e.status="LPM: zaznacz/przeciągnij; Ctrl+C: kopiuj; Ctrl+V: wklej, LPM zatwierdza; Esc: anuluj; M: kamera".into();}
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
        Action::Blank=>{if retzar::picker::confirm("Usuńac wszystkie obiekty? Mozna cofnac."){apply(w,e,Edit::Blank);}}
        Action::Save|Action::SaveAs=>match save_map(e,matches!(a,Action::SaveAs),file_dialog::owner(w)){
            Ok(Some(p))=>{e.status=format!("Zapisano: {}",p.display());e.dirty=false;}
            Ok(None)=>(),Err(err)=>e.status=format!("Blad zapisu: {err}"),
        },
        Action::Undo=>history(w,e,true),Action::Redo=>history(w,e,false),
        Action::Fit=>{
            let side=e.edit.state.grid.side as f32*32.;
            let viewport=e.layout().viewport(size);
            e.scale=(side/viewport.x.min(viewport.y).max(64.)).clamp(0.5,64.);
            e.center=Vec2::new(side/2.,-side/2.)-e.layout().offset()*e.scale;
        }
        Action::Delete=>{if e.group.len()>1{apply_group(w,e,None);}else if let Some(id)=e.selected{apply(w,e,Edit::Delete{id});e.brush=Brush::Select;}}
        Action::Copy=>{copy_selection(w,e);}
        Action::Paste=>begin_paste(w,e),
        Action::DuplicateSelection=>{if copy_selection(w,e){begin_paste(w,e);}}
        Action::Select=>{e.brush=Brush::Select;e.drag=None;e.popup=None;if matches!(e.page,Page::Players|Page::New|Page::Properties|Page::Locator){e.page=if e.category==0{Page::Terrain}else{Page::Objects};}},
        Action::Page(p)=>{e.page=p;e.brush=Brush::Select;e.locator_offset=0;},
        Action::Owner(d)=>{e.owner=step_u8(e.owner-1,d,7)+1;e.brush=Brush::Select;refresh_palette(e);}
        Action::Category=>{e.category=(e.category+1)%4;e.brush=Brush::Select;refresh_palette(e);}
        Action::Scroll(d)=>{e.scroll=(e.scroll as i32+d as i32).clamp(0,10000)as usize;}
        Action::Brush(b)=>{e.brush=b;if b==Brush::Start{e.page=if e.category==0{Page::Terrain}else{Page::Objects};}}
        Action::Rotate=>{e.orientation=(e.orientation+1)%4;if e.brush==Brush::Cliff{e.cliff=(e.cliff+1)%84;}}
        Action::RotateLeft=>{e.orientation=(e.orientation+3)%4;if e.brush==Brush::Cliff{e.cliff=(e.cliff+83)%84;}}
        Action::Radius(d)=>e.radius=(e.radius as i32+d as i32).clamp(0,8)as u8,
        Action::Tree(d)=>{e.tree=step_u8(e.tree,d,31);e.brush=Brush::Tree;}
        Action::TreePick(n)=>{e.tree=n.min(31);e.brush=Brush::Tree;}
        Action::CliffPick(n)=>{e.cliff=n.min(83);e.brush=Brush::Cliff;}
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
    let after=e.layout();
    if before!=after{e.center+=(before.offset()-after.offset())*e.scale;}
    e.ui_dirty=true;
}
fn copy_selectable(o:&world::MapObject)->bool{
    o.id!=0&&(o.selectable()||o.class==world::class::GROUND_OBJECT&&world::mod_objects::active().objects.iter().any(|entry|entry.key==o.custom_image))
}
fn hide_paste_preview(w:&mut World,e:&mut Editor){
    for &entity in &e.paste_entities{if let Some(mut v)=w.get_mut::<Visibility>(entity){*v=Visibility::Hidden;}}
    e.paste_preview_cell=None;
}
fn clear_clipboard(w:&mut World,e:&mut Editor){
    for entity in e.paste_entities.drain(..){w.despawn(entity);}
    e.clipboard_visuals.clear();
    for h in e.clipboard_images.drain(..){w.resource_mut::<Assets<Image>>().remove(h.id());}
    e.clipboard=None;e.paste_preview_cell=None;
}
fn copy_selection(w:&mut World,e:&mut Editor)->bool{
    let result=(||->Result<_>{
        let ids=if e.group.len()>1{e.group.clone()}else{e.selected.into_iter().collect::<Vec<_>>()};
        let clip=e.edit.copy_selection(&ids,&e.selected_trees)?;
        let scene=e.opened.as_ref().ok_or("Brak sceny")?;
        let ids=clip.objects.iter().map(|o|o.id).collect::<std::collections::BTreeSet<_>>();
        let trees=clip.trees.iter().map(|(c,_)|*c).collect::<std::collections::BTreeSet<_>>();
        let mut found_ids=std::collections::BTreeSet::new();let mut found_trees=std::collections::BTreeSet::new();
        let mut visuals=Vec::new();let mut images=std::collections::HashMap::new();
        let origin=clipboard_translation(clip.anchor);
        for (v,&entity) in scene.visuals.iter().zip(&scene.visual_entities){
            if matches!(v.layer,world::Layer::Shadow){continue;}
            if v.tree{
                let cell=tree_visual_cell(v.footprint);
                if !trees.contains(&cell){continue;}found_trees.insert(cell);
            }else{
                let Some(o)=scene.mission.objects.get(v.object)else{continue;};
                if !ids.contains(&o.id){continue;}found_ids.insert(o.id);
            }
            let sprite=w.get::<Sprite>(entity).ok_or("Brak sprite'u zaznaczonego obiektu")?.clone();
            let mut transform=w.get::<Transform>(entity).ok_or("Brak kotwicy sprite'u")?.clone();
            transform.translation-=origin;transform.translation.z=500.+transform.translation.z*0.001;
            let image_id=sprite.image.id();
            if !images.contains_key(&image_id){
                let image=w.resource::<Assets<Image>>().get(image_id).ok_or("Brak tekstury obiektu")?.clone();
                images.insert(image_id,image);
            }
            visuals.push((sprite,transform));
        }
        if found_ids!=ids||found_trees!=trees{return Err("Nie wszystkie zaznaczone elementy mają podgląd graficzny".into());}
        Ok((clip,visuals,images))
    })();
    match result{
        Ok((clip,mut visuals,images))=>{
            clear_clipboard(w,e);
            let mut handles=std::collections::HashMap::new();
            for (id,image) in images{
                let h=w.resource_mut::<Assets<Image>>().add(image);e.clipboard_images.push(h.clone());handles.insert(id,h);
            }
            for (sprite,_) in &mut visuals{
                sprite.image=handles[&sprite.image.id()].clone();sprite.color=Color::srgba(0.25,1.,0.35,0.65);
            }
            e.status=format!("Skopiowano {} elementów. Ctrl+V: wybierz miejsce.",clip.len());
            e.clipboard=Some(clip);e.clipboard_visuals=visuals;e.brush=Brush::Select;e.ui_dirty=true;true
        }
        Err(err)=>{e.status=format!("Nie skopiowano: {err}");e.ui_dirty=true;false}
    }
}
fn begin_paste(w:&mut World,e:&mut Editor){
    if e.clipboard.is_none(){e.status="Schowek pusty. Zaznacz elementy i naciśnij Ctrl+C.".into();return;}
    if let Err(err)=e.edit.clipboard_paste_allowed(){e.status=format!("Wklejanie niedostępne: {err}");return;}
    if e.paste_entities.is_empty(){
        for (sprite,transform) in &e.clipboard_visuals{
            e.paste_entities.push(w.spawn((sprite.clone(),transform.clone(),Visibility::Hidden,RenderLayers::layer(1))).id());
        }
    }
    e.brush=Brush::Paste;e.pan_mode=false;e.pan_drag=None;e.drag=None;e.marquee=None;e.last_paint=None;e.paste_preview_cell=None;
    if matches!(e.page,Page::Players|Page::New|Page::Properties|Page::Locator){e.page=Page::Objects;}
    e.status=if e.clipboard.as_ref().is_some_and(|c|c.len()>128){"LPM: wstaw grupę; duża grupa – dokładna kontrola po kliknięciu; Esc/PPM: anuluj".into()}else{"LPM: wstaw kopię; Esc/PPM: anuluj. Możesz wstawiać wielokrotnie.".into()};
    e.ui_dirty=true;
}
fn clipboard_translation(anchor:[u16;2])->Vec3{Vec3::new(anchor[0]as f32*32.,-(anchor[1]as f32)*32.,0.)}
fn tree_visual_cell(footprint:[f32;4])->[u16;2]{[(footprint[0]/32.)as u16,(-footprint[1]/32.-1.)as u16]}
fn update_paste_preview(w:&mut World,e:&mut Editor){
    let cell=if e.brush==Brush::Paste&&!e.pan_mode&&e.pan_drag.is_none()&&e.popup.is_none()&&!matches!(e.page,Page::Players|Page::New|Page::Properties|Page::Locator){e.hover_cell}else{None};
    if cell.is_none(){if e.paste_preview_cell.is_some()||e.paste_entities.iter().any(|&id|w.get::<Visibility>(id).is_some_and(|v|*v!=Visibility::Hidden)){hide_paste_preview(w,e);}return;}
    if cell==e.paste_preview_cell{return;}
    let (Some(cell),Some(clip),Some(scene))=(cell,&e.clipboard,&e.opened)else{return;};
    let valid=e.edit.clipboard_can_paste(clip,cell,&scene.library);
    let offset=clipboard_translation(cell);
    for ((_,base),&entity) in e.clipboard_visuals.iter().zip(&e.paste_entities){
        if let Some(mut transform)=w.get_mut::<Transform>(entity){*transform=base.clone();transform.translation+=offset;}
        if let Some(mut sprite)=w.get_mut::<Sprite>(entity){sprite.color=if valid{Color::srgba(0.25,1.,0.35,0.65)}else{Color::srgba(1.,0.18,0.18,0.65)};}
        if let Some(mut v)=w.get_mut::<Visibility>(entity){*v=Visibility::Visible;}
    }
    e.paste_preview_cell=Some(cell);
}
fn apply_paste(w:&mut World,e:&mut Editor,cell:[u16;2]){
    let result=(||->Result<_>{
        let clip=e.clipboard.as_ref().ok_or("Schowek pusty")?;
        let scene=e.opened.as_ref().ok_or("Brak sceny")?;
        let (next,ids)=e.edit.propose_paste(clip,cell,&scene.library)?;
        let rendered=prepare(&e.assets,&next,&e.stem)?;
        Ok((next,ids,rendered))
    })();
    match result{
        Ok((next,ids,rendered))=>{
            let count=e.clipboard.as_ref().map_or(0,Clipboard::len);
            e.edit.commit(next);swap_scene(w,e,rendered);
            e.selected=ids.first().copied();e.group=ids;e.selected_trees.clear();
            e.dirty=true;e.status=format!("Wstawiono {count} elementów. Ctrl+Z: cofnij całą kopię; LPM: kolejna.");
        }
        Err(err)=>e.status=format!("Wklejenie odrzucone: {err}"),
    }
    e.ui_dirty=true;e.paste_preview_cell=None;
}
fn apply_group(w:&mut World,e:&mut Editor,delta:Option<[i32;2]>){
    let result=(||->Result<_>{
        let s=e.opened.as_ref().ok_or("Brak sceny")?;
        let next=e.edit.propose_group(&e.group,delta,&s.library)?;
        let rendered=prepare(&e.assets,&next,&e.stem)?;
        Ok((next,rendered))
    })();
    match result{
        Ok((next,rendered))=>{
            let count=e.group.len();
            e.edit.commit(next);swap_scene(w,e,rendered);
            if delta.is_none(){e.group.clear();e.selected=None;}
            e.dirty=true;e.status=format!("Zmieniono {count} obiektów jako jedną operację.");
        }
        Err(err)=>e.status=format!("Odrzucono operację grupową: {err}"),
    }
    e.ui_dirty=true;
}
fn inside_rect(point:Vec2,a:Vec2,b:Vec2)->bool{
    let lo=a.min(b);let hi=a.max(b);
    point.x>=lo.x&&point.y>=lo.y&&point.x<=hi.x&&point.y<=hi.y
}
fn spawn_area_rect(a:[u16;2],b:[u16;2])->[u16;4]{
    [a[0].min(b[0]),a[1].min(b[1]),a[0].max(b[0]),a[1].max(b[1])]
}
fn map_cell(center:Vec2,scale:f32,p:Vec2,size:Vec2,side:usize)->Option<[u16;2]>{
    let point=center+Vec2::new(p.x-size.x/2.,size.y/2.-p.y)*scale;
    let x=(point.x/32.).floor();let y=(-point.y/32.).floor();
    (x>=0.&&y>=0.&&x<side as f32&&y<side as f32).then_some([x as u16,y as u16])
}
fn finish_marquee(e:&mut Editor,a:Vec2,b:Vec2,size:Vec2){
    let mut counts=std::collections::BTreeMap::new();
    for o in &e.edit.state.mission.objects{*counts.entry(o.id).or_insert(0usize)+=1;}
    let mut ids=Vec::new();
    for o in &e.edit.state.mission.objects{
        if !copy_selectable(o)||counts.get(&o.id)!=Some(&1){continue;}
        let world=Vec2::new(o.x as f32*32.+16.,-(o.y as f32*32.+16.));
        let p=Vec2::new(size.x/2.+(world.x-e.center.x)/e.scale,size.y/2.-(world.y-e.center.y)/e.scale);
        if e.layout().map_contains(p,size)&&inside_rect(p,a,b){ids.push(o.id);}
        if ids.len()>MAX_CLIPBOARD_ITEMS{
            e.status="Zaznaczenie przekracza 4096 elementów; wybierz mniejszy obszar.".into();e.ui_dirty=true;return;
        }
    }
    let mut trees=Vec::new();let grid=&e.edit.state.grid;
    for (i,&v) in grid.cells.iter().enumerate(){
        if v>>11==0{continue;}
        let cell=[(i%grid.side)as u16,(i/grid.side)as u16];
        let world=Vec2::new(cell[0]as f32*32.+16.,-(cell[1]as f32*32.+16.));
        let p=Vec2::new(size.x/2.+(world.x-e.center.x)/e.scale,size.y/2.-(world.y-e.center.y)/e.scale);
        if e.layout().map_contains(p,size)&&inside_rect(p,a,b){trees.push(cell);}
        if ids.len()+trees.len()>MAX_CLIPBOARD_ITEMS{e.status="Zaznaczenie przekracza 4096 elementów; wybierz mniejszy obszar.".into();e.ui_dirty=true;return;}
    }
    e.group=if ids.len()>1{ids.clone()}else{vec![]};e.selected_trees=trees;
    e.selected=ids.first().copied();
    e.status=format!("Zaznaczono {} obiektów i {} drzew",ids.len(),e.selected_trees.len());e.ui_dirty=true;
}
fn click_map(w:&mut World,e:&mut Editor,p:Vec2,size:Vec2,left:bool,right:bool){
    let point=e.center+Vec2::new(p.x-size.x/2.,size.y/2.-p.y)*e.scale;
    let x=(point.x/32.).floor();let y=(-point.y/32.).floor();
    let n=e.edit.state.grid.side as f32;
    if x<0.||y<0.||x>=n||y>=n{return;}
    let cell=[x as u16,y as u16];
    if right&&e.brush!=Brush::Select{e.brush=Brush::Select;hide_paste_preview(w,e);e.ui_dirty=true;return;}
    if left&&e.brush==Brush::Paste{apply_paste(w,e,cell);return;}
    if left&&e.brush==Brush::Select{
        e.group.clear();e.selected_trees.clear();
        e.selected=e.opened.as_ref().and_then(|s|retzar::selection::pointed(&s.mission,&s.library,&s.visuals,
            [point.x,point.y],|_,o|copy_selectable(o)).and_then(|i|s.mission.objects.get(i).map(|o|o.id)));
        if let Some(id)=e.selected{
            if e.edit.state.mission.objects.iter().filter(|o|o.id==id).nth(1).is_some(){
                e.status=format!("ID {id} należy do kilku obiektów tej mapy. Edycja po ID jest zablokowana.");
                e.selected=None;
            }
        }
        if e.selected.is_none()&&e.edit.state.grid.cells[cell[1]as usize*e.edit.state.grid.side+cell[0]as usize]>>11!=0{e.selected_trees.push(cell);e.status="Zaznaczono drzewo".into();}
        e.ui_dirty=true;return;
    }
    if right&&e.group.len()>1{
        if let Some(o)=e.edit.state.mission.objects.iter().find(|o|Some(o.id)==e.selected){
            let delta=[cell[0]as i32-o.x as i32,cell[1]as i32-o.y as i32];
            if delta!=[0,0]{apply_group(w,e,Some(delta));}
        }
        return;
    }
    let op=if right{e.selected.map(|id|Edit::Move{id,cell})}
        else if left{match e.brush{
            Brush::Select=>None,Brush::Place(nation,class_id)=>Some(Edit::Place{owner:e.owner,nation,class_id,cell,orientation:e.orientation}),
            Brush::Scenery(index)=>Some(Edit::Scenery{index,cell}),
            Brush::Neutral(class_id)=>Some(Edit::Neutral{class_id,cell,amount:e.amount}),
            Brush::Duplicate(id)=>Some(Edit::Duplicate{id,cell}),Brush::Paste=>None,
            Brush::Surface(kind)=>Some(Edit::Paint{cell,kind,radius:e.radius}),
            Brush::Tree=>Some(Edit::Forest{cell,image:e.tree,radius:e.radius}),
            Brush::Cliff=>Some(Edit::Cliff{cell,frame:Some(e.cliff)}),
            Brush::EraseCliff=>Some(Edit::Cliff{cell,frame:None}),
            Brush::Start=>Some(Edit::Player{owner:e.owner,change:PlayerEdit::Start(cell)}),
        }}else{None};
    if let Some(op)=op{apply(w,e,op);}
}
/// Cursor delta is in logical screen pixels; the camera uses world pixels.
fn pan_delta(delta:Vec2,scale:f32)->Vec2{Vec2::new(-delta.x,delta.y)*scale}
fn toolbar_help(a:Action)->Option<&'static str>{Some(match a{
    Action::New=>"Nowa mapa (Ctrl+N)",Action::Open=>"Otwórz mapę (Ctrl+O)",
    Action::Save=>"Zapisz kopię mapy (Ctrl+S)",Action::Select=>"Zaznaczanie obiektów (Esc)",
    Action::Pan=>"Przesuwanie mapy myszą (M lub środkowy przycisk)",
    Action::Delete=>"Usuń zaznaczony obiekt (Del)",Action::Properties=>"Właściwości obiektu",
    Action::ToggleWorkspace=>"Pokaż/ukryj katalog obiektów",Action::Page(Page::Locator)=>"Lokalizator obiektów",Action::Mini=>"Pokaż/ukryj minimapę",
    Action::Undo=>"Cofnij (Ctrl+Z)",Action::Redo=>"Ponów (Ctrl+Y)",
    Action::Fit=>"Pokaż całą mapę (Home)",Action::Help=>"Sterowanie edytorem",
    Action::OwnerPick(_)=>"Wybierz gracza (kolor nie zmienia nacji obiektu)",
    Action::RotateLeft=>"Obróć w lewo (wariant wstawianego obiektu)",Action::Rotate=>"Obróć w prawo (wariant wstawianego obiektu)",
    Action::RadiusSet(_)=>"Rozmiar pędzla terenu",_=>return None,
})}
fn update(w:&mut World){
    let (size,cursor,pixels)={
        let mut q=w.query_filtered::<&Window,With<PrimaryWindow>>();
        let Ok(win)=q.single(w)else{return};
        (Vec2::new(win.width(),win.height()),win.cursor_position(),[win.physical_width(),win.physical_height()])
    };
    if size.x<1.||size.y<1.{return;}
    let (left,right,held,released,middle_pressed,middle_held,alt,ctrl,actions,pan)={
        let mouse=w.resource::<ButtonInput<MouseButton>>();let keys=w.resource::<ButtonInput<KeyCode>>();
        let ctrl=keys.pressed(KeyCode::ControlLeft)||keys.pressed(KeyCode::ControlRight);
        let shift=keys.pressed(KeyCode::ShiftLeft)||keys.pressed(KeyCode::ShiftRight);
        let mut a=Vec::new();
        if ctrl&&keys.just_pressed(KeyCode::KeyS){a.push(if shift{Action::SaveAs}else{Action::Save});}
        if ctrl&&keys.just_pressed(KeyCode::KeyO){a.push(Action::Open);}
        if ctrl&&keys.just_pressed(KeyCode::KeyN){a.push(Action::New);}
        if ctrl&&keys.just_pressed(KeyCode::KeyZ){a.push(Action::Undo);}
        if ctrl&&keys.just_pressed(KeyCode::KeyY){a.push(Action::Redo);}
        if ctrl&&keys.just_pressed(KeyCode::KeyC){a.push(Action::Copy);}
        if ctrl&&keys.just_pressed(KeyCode::KeyV){a.push(Action::Paste);}
        if ctrl&&keys.just_pressed(KeyCode::KeyD){a.push(Action::DuplicateSelection);}
        if keys.just_pressed(KeyCode::Delete){a.push(Action::Delete);}
        if keys.just_pressed(KeyCode::Home){a.push(Action::Fit);}
        if keys.just_pressed(KeyCode::Escape){a.push(Action::Select);}
        if keys.just_pressed(KeyCode::KeyR){a.push(Action::Rotate);}
        if !ctrl&&keys.just_pressed(KeyCode::KeyM){a.push(Action::Pan);}
        let x=keys.pressed(KeyCode::ArrowRight)as i32-keys.pressed(KeyCode::ArrowLeft)as i32;
        let y=keys.pressed(KeyCode::ArrowUp)as i32-keys.pressed(KeyCode::ArrowDown)as i32;
        (mouse.just_pressed(MouseButton::Left),mouse.just_pressed(MouseButton::Right),mouse.pressed(MouseButton::Left),mouse.just_released(MouseButton::Left),mouse.just_pressed(MouseButton::Middle),mouse.pressed(MouseButton::Middle),keys.pressed(KeyCode::AltLeft)||keys.pressed(KeyCode::AltRight),ctrl,a,Vec2::new(x as f32,y as f32))
    };
    let scroll=w.resource::<AccumulatedMouseScroll>().delta.y;
    let dt=w.resource::<Time>().delta_secs().min(0.1);
    w.resource_scope(|w,mut e:Mut<Editor>|{
        let e=&mut *e;
        if let Some(job)=&e.opening{
            if job.is_finished(){
                let job=e.opening.take().unwrap();
                e.status=match job.join(){
                    Ok(Ok(Some(OpenedMap{path,doc,rendered})))=>{
                        if let Some(parent)=path.parent(){e.last_folder=parent.to_owned();}
                        install_document(w,e,doc,name(&path),false,rendered);
                        trace_open(&e.output.with_file_name("editor-open.log"),"Mapa otwarta");
                        format!("Otwarto {}",path.display())
                    }
                    Ok(Ok(None))=>"Anulowano otwieranie mapy".into(),
                    Ok(Err(err))=>format!("Błąd otwarcia: {err}"),
                    Err(_)=>"Błąd wątku wczytującego mapę".into(),
                };
                e.ui_dirty=true;
            }else{
                refresh_ui(w,e,size,pixels);
                return;
            }
            // Discard input from the dialog. Update the camera for the newly loaded map.
            if let Some(mut transform)=w.get_mut::<Transform>(e.camera.unwrap()){
                transform.translation.x=e.center.x;transform.translation.y=e.center.y;
            }
            if let Some(mut projection)=w.get_mut::<Projection>(e.camera.unwrap()){
                if let Projection::Orthographic(p)=&mut *projection{p.scale=e.scale;}
            }
            refresh_ui(w,e,size,pixels);
            return;
        }
        for a in actions{act(w,e,a,size);if e.opening.is_some(){return;}}
        let layout=e.layout();
        let speed=450.*dt*e.scale;
        if e.marquee.is_none()&&!e.picking_spawn_area{e.center+=pan*speed;}
        if scroll!=0.&&e.marquee.is_none()&&!e.picking_spawn_area{
            if cursor.is_some_and(|p|layout.panel_contains(p,size))&&matches!(e.page,Page::Objects|Page::Terrain){
                act(w,e,Action::Scroll(if scroll>0.{-3}else{3}),size);
            }else{e.scale=(e.scale*1.15f32.powf(-scroll.clamp(-4.,4.))).clamp(0.5,64.);}
        }
        let edge=e.edit.state.grid.side as f32*32.;
        e.center=e.center.clamp(Vec2::new(-edge/2.,-edge*1.5),Vec2::new(edge*1.5,edge/2.));
        if !held{e.last_paint=None;}
        let hint=if e.popup.is_none() && !matches!(e.page,Page::Players|Page::New|Page::Properties|Page::Locator){
            cursor.filter(|p|p.y>=23.&&p.y<49.).and_then(|p|e.buttons.iter().rev().find(|(r,_)|r.contains(p)).and_then(|(_,a)|toolbar_help(*a)))
        }else{None};
        if e.toolbar_hint!=hint{e.toolbar_hint=hint;e.ui_dirty=true;}
        if let Some(p)=cursor{
            let point=e.center+Vec2::new(p.x-size.x/2.,size.y/2.-p.y)*e.scale;
            let in_map=layout.map_contains(p,size);
            let (x,y)=((point.x/32.).floor(),(-point.y/32.).floor());
            let cell=if in_map&&x>=0.&&y>=0.&&x<edge/32.&&y<edge/32.{Some([x as u16,y as u16])}else{None};
            if e.hover_cell!=cell{e.hover_cell=cell;e.ui_dirty=true;}
            let modal=matches!(e.page,Page::Players|Page::New|Page::Properties|Page::Locator);
            let mini_chrome=e.show_minimap&&e.mini.w>0&&Rect{x:e.mini.x-4,y:e.mini.y-24,w:e.mini.w+8,h:e.mini.h+28}.contains(p);
            if mini_chrome&&e.brush==Brush::Paste{e.hover_cell=None;}
            if e.picking_spawn_area{
                // Store the anchor in map coordinates, never in screen pixels:
                // window resize / DPI changes must not move the selected cell.
                if right||middle_pressed||modal||e.popup.is_some(){
                    e.picking_spawn_area=false;e.spawn_area_start=None;e.status="Anulowano wybór obszaru posiłków.".into();
                }else if let Some(start)=e.spawn_area_start{
                    if released||!held{
                        e.spawn_area_start=None;
                        if let Some(end)=cell.filter(|_|!mini_chrome){
                            let rect=spawn_area_rect(start,end);e.picked_spawn_area=Some(rect);e.picking_spawn_area=false;
                            e.status=format!("Obszar posiłków: ({}, {}) – ({}, {}). Otwórz Nowy wyzwalacz lub Edytuj posiłki.",rect[0],rect[1],rect[2],rect[3]);
                        }else{e.status="Zakończ zaznaczenie na mapie. Spróbuj ponownie.".into();}
                    }
                }else if left&&!mini_chrome{
                    e.spawn_area_start=cell;
                }
                if mini_chrome{e.hover_cell=None;}
                e.ui_dirty=true;refresh_ui(w,e,size,pixels);return;
            }
            if let Some((start,_))=e.marquee{
                if modal||e.popup.is_some()||middle_pressed||right{
                    e.marquee=None;e.ui_dirty=true;
                }else if released||!held{
                    e.marquee=None;
                    if in_map&&!mini_chrome{
                        if (p-start).length_squared()>=25.{finish_marquee(e,start,p,size);}
                        else{click_map(w,e,p,size,true,false);}
                    }
                    e.ui_dirty=true;
                }else{
                    let end=p.clamp(Vec2::new(layout.map_left()as f32,layout.top as f32),Vec2::new(layout.map_right(size.x as i32)as f32-1.,size.y-layout.bottom as f32-1.));
                    e.marquee=Some((start,end));e.ui_dirty=true;
                }
                refresh_ui(w,e,size,pixels);return;
            }
            if left&&!modal&&!mini_chrome&&e.popup.is_none()&&layout.resize_edge(p,size){
                e.resize_workspace=true;e.drag=None;e.last_paint=None;e.pan_drag=None;
            }
            if e.resize_workspace{
                if held{
                    let old=e.layout();
                    let requested=if e.workspace_right{size.x-p.x}else{p.x};
                    e.workspace_width=(requested.round()as i32).clamp(210,420.min((size.x as i32-320).max(210)));
                    let new=e.layout();e.center+=(old.offset()-new.offset())*e.scale;
                    e.ui_dirty=true;
                }else{e.resize_workspace=false;}
                if let Some(mut t)=w.get_mut::<Transform>(e.camera.unwrap()){t.translation.x=e.center.x;t.translation.y=e.center.y;}
                refresh_ui(w,e,size,pixels);return;
            }
            // Capture only when the drag starts inside the actual map. A pan
            // never reaches click_map, placement, terrain painting or history.
            if e.pan_drag.is_none() && !modal && !mini_chrome && in_map && e.popup.is_none() &&
                (middle_pressed || (left && e.pan_mode)){
                e.pan_drag=Some((p,middle_pressed));e.drag=None;e.last_paint=None;
            }
            let panning=e.pan_drag.is_some();
            if let Some((previous,middle))=e.pan_drag{
                if (if middle{middle_held}else{held})&&!modal&&e.popup.is_none(){
                    e.center+=pan_delta(p-previous,e.scale);
                    e.center=e.center.clamp(Vec2::new(-edge/2.,-edge*1.5),Vec2::new(edge*1.5,edge/2.));
                    e.pan_drag=Some((p,middle));e.ui_dirty=true;
                }else{e.pan_drag=None;e.ui_dirty=true;}
                e.hover_cell=None;
            }else if e.show_minimap&&e.mini.contains(p)&&held&&!modal&&e.popup.is_none(){
                let uv=Vec2::new((p.x-e.mini.x as f32)/e.mini.w as f32,(p.y-e.mini.y as f32)/e.mini.h as f32);
                e.center=Vec2::new(uv.x*edge,-uv.y*edge)-layout.offset()*e.scale;
                e.ui_dirty=true;
            }else if left{
                if let Some(a)=e.buttons.iter().rev().find(|(r,_)|r.contains(p)).map(|(_,a)|*a){
                    act(w,e,a,size);
                }else if e.popup.is_some(){e.popup=None;e.ui_dirty=true;}
                else if !modal&&!mini_chrome&&in_map{
                    if e.brush==Brush::Select&&(alt||ctrl){
                        click_map(w,e,p,size,true,false);
                        e.drag=e.selected.map(|id|(id,ctrl));
                    }else if e.brush==Brush::Select{
                        e.marquee=Some((p,p));e.ui_dirty=true;
                    }else{
                        e.group.clear();click_map(w,e,p,size,true,false);
                        e.last_paint=cell;
                    }
                }
            }else if right{
                if e.popup.is_some(){e.popup=None;e.ui_dirty=true;}
                else if !modal&&!mini_chrome&&in_map{if e.pan_mode{act(w,e,Action::Select,size);}else{click_map(w,e,p,size,false,true);}}
            }
            if released&&!panning{
                if let Some((id,copy))=e.drag.take(){
                    if let Some(cell)=cell.filter(|_|!modal&&!mini_chrome&&e.popup.is_none()){
                        let op=if copy{Edit::Duplicate{id,cell}}else{Edit::Move{id,cell}};
                        apply(w,e,op);
                    }
                }
            }
            if held&&!panning&&!modal&&e.popup.is_none()&&!mini_chrome{
                if p.x>=layout.map_right(size.x as i32)as f32&&p.x<(layout.map_right(size.x as i32)+SCROLL)as f32&&p.y>=layout.top as f32&&p.y<size.y-layout.bottom as f32{
                    let t=((p.y-layout.top as f32)/(size.y-layout.top as f32-layout.bottom as f32).max(1.)).clamp(0.,1.);
                    e.center.y=-edge*t;e.ui_dirty=true;
                }else if p.y>=size.y-layout.bottom as f32&&p.y<size.y-layout.bottom as f32+SCROLL as f32&&p.x>=layout.map_left()as f32&&p.x<layout.map_right(size.x as i32)as f32{
                    let t=((p.x-layout.map_left()as f32)/(size.x-layout.panel as f32-SCROLL as f32).max(1.)).clamp(0.,1.);
                    e.center.x=edge*t;e.ui_dirty=true;
                }else if !left&&e.drag.is_none()&&cell.is_some()&&e.last_paint.is_some()&&cell!=e.last_paint&&matches!(e.brush,Brush::Surface(_)|Brush::Tree|Brush::Cliff|Brush::EraseCliff){
                    e.last_paint=cell;
                    click_map(w,e,p,size,true,false);
                }
            }
        }else{if e.brush==Brush::Paste{e.hover_cell=None;}if e.marquee.take().is_some(){e.ui_dirty=true;}if e.picking_spawn_area{e.hover_cell=None;if released||!held{e.spawn_area_start=None;e.status="Zakończ zaznaczenie na mapie. Spróbuj ponownie.".into();}e.ui_dirty=true;}if released{e.drag=None;e.resize_workspace=false;}if e.pan_drag.take().is_some(){e.ui_dirty=true;}}
        if pan!=Vec2::ZERO||scroll!=0.{e.ui_dirty=true;}
        if let Some(mut t)=w.get_mut::<Transform>(e.camera.unwrap()){t.translation.x=e.center.x;t.translation.y=e.center.y;}
        if let Some(mut p)=w.get_mut::<Projection>(e.camera.unwrap()){
            if let Projection::Orthographic(p)=&mut *p{p.scale=e.scale;}
        }
        refresh_ui(w,e,size,pixels);
    });
}
struct Canvas<'a>{image:Bitmap,scale:Vec2,font:&'a UiFont,buttons:Vec<(Rect,Action)>,origin_x:i32}
impl Canvas<'_>{
    fn pixel_rect(&self,r:Rect)->Rect{
        let x=((r.x+self.origin_x)as f32*self.scale.x).round() as i32;
        let y=(r.y as f32*self.scale.y).round() as i32;
        Rect{x,y,w:(((r.x+self.origin_x+r.w) as f32*self.scale.x).round() as i32)-x,
            h:(((r.y+r.h) as f32*self.scale.y).round() as i32)-y}
    }
    fn fill(&mut self,r:Rect,color:[u8;4]){
        let r=self.pixel_rect(r);
        let w=self.image.width as i32;let h=self.image.height as i32;
        for y in r.y.max(0)..(r.y+r.h).min(h){for x in r.x.max(0)..(r.x+r.w).min(w){
            let i=(y*w+x)as usize*4;self.image.rgba[i..i+4].copy_from_slice(&color);
        }}
    }
    fn text(&mut self,x:i32,y:i32,max:i32,s:&str,c:[u8;3]){
        if max<=0{return;}
        let r=self.pixel_rect(Rect{x,y,w:max,h:1});
        let max=r.w.max(0) as usize;
        // Bound measurement cost even when a map reports thousands of missing pictures.
        let prefix:String=s.chars().take(512).collect();
        let t=if prefix.len()==s.len() && self.font.measure(&prefix)<=max{prefix}else{
            let ellipsis="…";
            if self.font.measure(ellipsis)>max{return;}
            let ends:Vec<_>=std::iter::once(0).chain(prefix.char_indices().map(|(i,c)|i+c.len_utf8())).collect();
            let fit=ends.partition_point(|&end|self.font.measure(&format!("{}{ellipsis}",&prefix[..end]))<=max);
            format!("{}{ellipsis}",&prefix[..ends[fit.saturating_sub(1)]])
        };
        self.font.draw(&mut self.image.rgba,self.image.width as usize,self.image.height as usize,&t,r.x,r.y,c);
    }
    fn button(&mut self,r:Rect,label:&str,a:Action,active:bool){
        self.bevel(r,active);
        self.text(r.x+5,r.y+((r.h-16)/2).max(1),r.w-10,label,[0,0,0]);
        self.hit(r,a);
    }
    fn bevel(&mut self,r:Rect,down:bool){
        self.fill(r,[192,192,192,255]);
        let (hi,lo)=if down{([96,96,96,255],[255,255,255,255])}else{([255,255,255,255],[96,96,96,255])};
        self.fill(Rect{x:r.x,y:r.y,w:r.w,h:1},hi);
        self.fill(Rect{x:r.x,y:r.y,w:1,h:r.h},hi);
        self.fill(Rect{x:r.x,y:r.y+r.h-1,w:r.w,h:1},lo);
        self.fill(Rect{x:r.x+r.w-1,y:r.y,w:1,h:r.h},lo);
    }
    fn hit(&mut self,mut r:Rect,a:Action){r.x+=self.origin_x;self.buttons.push((r,a));}
    fn blit(&mut self,x:i32,y:i32,b:&Bitmap){
        let w=self.image.width as i32;let h=self.image.height as i32;
        let dst=self.pixel_rect(Rect{x,y,w:b.width as i32,h:b.height as i32});
        for dy in dst.y.max(0)..(dst.y+dst.h).min(h){for dx in dst.x.max(0)..(dst.x+dst.w).min(w){
            let sx=(dx-dst.x)*b.width as i32/dst.w;
            let sy=(dy-dst.y)*b.height as i32/dst.h;
            let i=(dy*w+dx)as usize*4;let j=(sy*b.width as i32+sx)as usize*4;
            self.image.rgba[i..i+4].copy_from_slice(&b.rgba[j..j+4]);
        }}
    }
}
fn label_brush(e:&Editor)->String{if e.pan_mode{return "Przesuwanie mapy".into();}match e.brush{
    Brush::Select=>"Zaznaczanie".into(),
    Brush::Place(n,c)=>e.palette.iter().find(|(nn,id,_)|*nn==n&&*id==c).map(|(_,_,s)|format!("{}: {s}",race(n))).unwrap_or("Wstaw obiekt".into()),
    Brush::Scenery(index)=>world::mod_objects::active().objects[index].label.clone(),
    Brush::Neutral(c)=>templates::NEUTRAL_CLASSES.iter().find(|(id,_)|*id==c).map(|(_,s)|(*s).to_string()).unwrap_or("Natura".into()),
    Brush::Duplicate(id)=>format!("Kopia #{id}"),Brush::Paste=>format!("Schowek: {} elementów",e.clipboard.as_ref().map_or(0,Clipboard::len)),Brush::Surface(k)=>format!("Teren {k}, pędzel {}",e.radius),
    Brush::Tree=>format!("Drzewa {}, pędzel {}",e.tree,e.radius),Brush::Cliff=>format!("Klif {}",e.cliff),
    Brush::EraseCliff=>"Usuń klif".into(),Brush::Start=>"Ustaw start gracza".into(),
}}
#[derive(Clone)]
struct TreeRow{label:String,level:i32,group:Option<bool>,action:Action,active:bool}
fn tree_rows(e:&Editor)->Vec<TreeRow>{
    let mut rows=Vec::new();
    if e.category==0{
        for (i,label) in ["Powierzchnia","Drzewa","Klify","Surowce i natura"].into_iter().enumerate(){
            let open=e.terrain_groups[i];
            rows.push(TreeRow{label:label.into(),level:0,group:Some(open),action:Action::TerrainGroup(i as u8),active:false});
            if !open{continue}
            let mut add=|label:String,a:Action,active:bool|rows.push(TreeRow{label,level:1,group:None,action:a,active});
            match i{
                0=>for k in 0..8u8{add(if k==0{"Woda".into()}else{format!("Teren {k}")},Action::Brush(Brush::Surface(k)),e.brush==Brush::Surface(k));},
                1=>{
                    add("Usuń drzewa".into(),Action::TreePick(0),e.brush==Brush::Tree&&e.tree==0);
                    // Expose the same supported frame indices as the old cycling tool.
                    // Placement still passes through the authoritative engine validator.
                    for frame in 1..=31u8{add(format!("Drzewo {frame}"),Action::TreePick(frame),e.brush==Brush::Tree&&e.tree==frame);}
                },
                2=>{
                    add("Usuń klif".into(),Action::Brush(Brush::EraseCliff),e.brush==Brush::EraseCliff);
                    for frame in 0..=83u8{add(format!("Klif {frame}"),Action::CliffPick(frame),e.brush==Brush::Cliff&&e.cliff==frame);}
                },
                _=>for &(id,label) in templates::NEUTRAL_CLASSES{
                    add(label.into(),Action::Brush(Brush::Neutral(id)),e.brush==Brush::Neutral(id));
                },
            }
        }
    }else if e.category==3{
        for (index,object) in world::mod_objects::active().objects.iter().enumerate(){
            let brush=Brush::Scenery(index);
            rows.push(TreeRow{label:object.label.clone(),level:0,group:None,action:Action::Brush(brush),active:e.brush==brush});
        }
    }else{
        for nation in world::editor_catalog::selectable_nations(){
            let open=e.expanded.get(nation as usize).copied().unwrap_or(false);
            rows.push(TreeRow{label:race(nation).into(),level:0,group:Some(open),action:Action::Group(nation),active:false});
            if !open{continue;}
            for (n,id,label) in &e.palette{
                if *n!=nation || world::class::is_unit(*id)!=(e.category==1){continue;}
                let brush=Brush::Place(nation,*id);
                rows.push(TreeRow{label:label.clone(),level:1,group:None,action:Action::Brush(brush),active:e.brush==brush});
            }
        }
    }
    rows
}
const COLORS:[[u8;4];8]=[[0,0,192,255],[224,0,0,255],[0,176,0,255],[176,0,176,255],[238,218,0,255],[0,184,184,255],[144,80,0,255],[242,144,0,255]];
const BLACK:[u8;3]=[0,0,0];
const GREY:[u8;4]=[192,192,192,255];
fn toolbar_icon(c:&mut Canvas,r:Rect,id:u8,a:Action,active:bool,art:&original_art::OriginalArt){
    c.bevel(r,active);c.hit(r,a);
    if let Some(icon)=art.icon(id){
        let x=r.x+(r.w-icon.width as i32)/2;let y=r.y+(r.h-icon.height as i32)/2;
        c.blit(x,y,icon);
        return;
    }
    let x=r.x+(r.w-16)/2;let y=r.y+(r.h-16)/2;
    let mut fill=|dx,dy,w,h,col|c.fill(Rect{x:x+dx,y:y+dy,w,h},col);
    let k=[0,0,0,255];let white=[255,255,255,255];let dark=[80,80,80,255];
    match id{
        0=>{fill(1,0,12,16,k);fill(2,1,10,14,white);fill(9,1,3,4,dark);}
        1=>{fill(0,3,15,12,k);fill(1,4,13,10,[225,191,70,255]);fill(1,1,7,4,[248,226,141,255]);fill(3,6,12,7,[255,224,100,255]);}
        2=>{fill(0,0,16,16,k);fill(1,1,14,14,[35,35,108,255]);fill(4,1,9,5,white);fill(3,9,10,6,white);fill(8,1,2,4,k);}
        3=>{for i in 0..11{fill(2,i,(i/2+1).min(7),1,k);}fill(5,9,3,6,k);}
        4=>{for i in 0..13{fill(i+1,i+1,3,2,[160,0,0,255]);fill(13-i,i+1,3,2,[160,0,0,255]);}}
        5=>{fill(0,1,14,15,dark);fill(1,2,12,13,white);for i in [5,8,11]{fill(3,i,8,1,k);}}
        6=>{fill(1,1,15,14,k);fill(2,2,13,12,[242,242,242,255]);fill(2,2,13,3,[0,0,128,255]);fill(3,7,3,6,[150,150,150,255]);}
        7=>{fill(1,3,14,10,[0,90,170,255]);fill(4,1,8,14,[0,90,170,255]);fill(4,3,5,5,[18,150,60,255]);fill(9,9,5,4,[18,150,60,255]);}
        8|9=>{let b=if id==8{0}else{10};for i in 0..6{let xx=if id==8{b+i}else{b-i};fill(xx,6-i,1,2*i+1,k);}fill(5,6,9,2,k);}
        14|15=>{for i in 0..7{let xx=if id==14{2+i}else{13-i};fill(xx,7-i/2,1,1+2*(i/2),k);}fill(5,7,7,2,k);fill(6,12,7,1,k);}
        13=>{fill(2,4,5,9,k);fill(9,4,5,9,k);fill(6,7,4,3,k);fill(1,10,7,5,k);fill(8,10,7,5,k);fill(3,5,2,4,dark);fill(10,5,2,4,dark);}
        10=>{fill(1,1,15,14,k);fill(2,2,13,12,[30,110,30,255]);fill(4,4,9,8,[225,225,225,255]);fill(5,5,7,6,[30,110,30,255]);}
        // Distinct mouse icon, a regular classic toolbar button.
        12=>{fill(6,0,4,2,k);fill(4,2,8,2,k);fill(3,4,10,10,k);fill(4,5,8,8,white);fill(5,13,6,2,k);fill(7,3,2,5,k);fill(4,8,8,1,k);}
        _=>{fill(3,1,10,2,k);fill(11,3,2,4,k);fill(7,7,5,2,k);fill(7,9,2,2,k);fill(7,13,2,2,k);}
    }
}
fn refresh_ui(w:&mut World,e:&mut Editor,size:Vec2,pixels:[u32;2]){
    update_paste_preview(w,e);
    let dims=[size.x.round()as i32,size.y.round()as i32];
    if !e.ui_dirty&&e.last_size==dims&&e.last_pixels==pixels{return;}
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
    // Classic red/green cursor footprint. It never writes a record.
    if e.brush!=Brush::Select{
        let preview=if let (Some(cell),Some(s))=(e.hover_cell,e.opened.as_ref()){
            match e.brush{
                Brush::Place(nation,class_id)=>{
                    let (sz,valid)=e.edit.placement_preview(Edit::Place{owner:e.owner,nation,class_id,cell,orientation:e.orientation},&s.library);
                    Some((cell,sz,valid))
                }
                Brush::Scenery(index)=>{
                    let (sz,valid)=e.edit.placement_preview(Edit::Scenery{index,cell},&s.library);
                    Some((cell,sz,valid))
                }
                Brush::Neutral(class_id)=>{
                    let (sz,valid)=e.edit.placement_preview(Edit::Neutral{class_id,cell,amount:e.amount},&s.library);
                    Some((cell,sz,valid))
                }
                Brush::Surface(_)|Brush::Tree=>Some(([cell[0].saturating_sub(e.radius as u16),cell[1].saturating_sub(e.radius as u16)],[(e.radius as usize)*2+1;2],true)),
                Brush::Cliff|Brush::EraseCliff|Brush::Start=>Some((cell,[1,1],true)),
                _=>None,
            }
        }else{None};
        if let Some((cell,[fw,fh],valid))=preview{
            let sz=Vec2::new(fw as f32*32.,fh as f32*32.);
            if let Some(mut sprite)=w.get_mut::<Sprite>(mark){
                sprite.custom_size=Some(sz);sprite.color=if valid{Color::srgba(0.1,0.9,0.2,0.35)}else{Color::srgba(0.9,0.1,0.1,0.45)};
            }
            if let Some(mut t)=w.get_mut::<Transform>(mark){
                t.translation.x=cell[0]as f32*32.+sz.x/2.;t.translation.y=-(cell[1]as f32*32.+sz.y/2.);
            }
            if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Visible;}
        }else if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Hidden;}
    }else if let Some(mut sprite)=w.get_mut::<Sprite>(mark){sprite.color=Color::srgba(0.2,0.9,0.3,0.25);}

    let [width,height]=dims;
    if width<640||height<480||width>8192||height>8192{return;}
    let [pw,ph]=pixels;
    if pw==0||ph==0||pw>16384||ph>16384{return;}
    let scale=Vec2::new(pw as f32/size.x,ph as f32/size.y);
    e.font.set_scale(scale.y);
    let mut c=Canvas{scale,image:Bitmap{width:pw,height:ph,rgba:vec![0;pw as usize*ph as usize*4]},font:&e.font,buttons:vec![],origin_x:0};
    let layout=e.layout();let Layout{panel,top,status,bottom,..}=layout;
    let left=layout.map_left();let right=layout.map_right(width);
    // Classic Windows 9x chrome, no game HUD and no brown texture.
    // Selected group footprints and marquee in the clipped map viewport.
    if e.brush==Brush::Select{
        let clip=|a:Vec2,b:Vec2|->Option<Rect>{
            let lo=a.min(b).max(Vec2::new(left as f32,top as f32));
            let hi=a.max(b).min(Vec2::new(right as f32,(height-bottom)as f32));
            (hi.x>=lo.x&&hi.y>=lo.y).then_some(Rect{x:lo.x as i32,y:lo.y as i32,w:(hi.x-lo.x).ceil()as i32+1,h:(hi.y-lo.y).ceil()as i32+1})
        };
        let mut outline=|r:Rect,col:[u8;4]|{for edge in [Rect{x:r.x,y:r.y,w:r.w,h:1},Rect{x:r.x,y:r.y+r.h-1,w:r.w,h:1},Rect{x:r.x,y:r.y,w:1,h:r.h},Rect{x:r.x+r.w-1,y:r.y,w:1,h:r.h}]{c.fill(edge,col);}};
        if e.group.len()>1{
            if let Some(scene)=&e.opened{
                for o in &scene.mission.objects{
                    if !e.group.contains(&o.id){continue;}
                    let [fw,fh]=if o.building()||matches!(o.class,world::class::RES_GOLD|world::class::RES_STONE){scene.library.cell_footprint(o)}
                        else if o.class==world::class::FISHPATCH{[2,2]}else{world::unit_cells(o.class)};
                    let a=Vec2::new(size.x/2.+(o.x as f32*32.-e.center.x)/e.scale,size.y/2.+(o.y as f32*32.+e.center.y)/e.scale);
                    let b=a+Vec2::new(fw as f32*32.,fh as f32*32.)/e.scale;
                    if let Some(r)=clip(a,b){outline(r,[80,255,80,255]);}
                }
            }
        }
        for &[x,y] in &e.selected_trees{
            let a=Vec2::new(size.x/2.+(x as f32*32.-e.center.x)/e.scale,size.y/2.+(y as f32*32.+e.center.y)/e.scale);
            if let Some(r)=clip(a,a+Vec2::splat(32.)/e.scale){outline(r,[80,255,80,255]);}
        }
        let live_area=if e.picking_spawn_area{e.spawn_area_start.zip(e.hover_cell).map(|(a,b)|spawn_area_rect(a,b))}else{None};
        if let Some([x1,y1,x2,y2])=live_area.or(e.picked_spawn_area){
            let a=Vec2::new(size.x/2.+(x1 as f32*32.-e.center.x)/e.scale,size.y/2.+(y1 as f32*32.+e.center.y)/e.scale);
            let b=Vec2::new(size.x/2.+((x2 as f32+1.)*32.-e.center.x)/e.scale,size.y/2.+((y2 as f32+1.)*32.+e.center.y)/e.scale);
            if let Some(r)=clip(a,b){outline(r,[255,210,60,255]);}
        }
        if let Some((a,b))=e.marquee{if let Some(r)=clip(a,b){outline(r,[255,255,255,255]);}}
    }
    c.fill(Rect{x:0,y:0,w:width,h:top},GREY);
    let menus=[("Plik",0u8,48),("Edycja",1,65),("Widok",2,65),("Mapa",3,56),("Pomoc",4,66)];
    let mut mx=2;
    let mut origins=[0;5];
    for (label,i,ww) in menus{
        origins[i as usize]=mx;
        let r=Rect{x:mx,y:0,w:ww,h:20};
        if e.popup==Some(i){c.bevel(r,true);}
        c.text(mx+6,2,ww-8,label,BLACK);c.hit(r,Action::Menu(i));mx+=ww;
    }
    c.fill(Rect{x:0,y:20,w:width,h:1},[100,100,100,255]);
    let mut tx=4;
    if e.show_toolbar{
    let tools=[(0,Action::New),(1,Action::Open),(2,Action::Save),(3,Action::Select),(4,Action::Delete),(14,Action::RotateLeft),(15,Action::Rotate),
        (5,Action::Properties),(6,Action::ToggleWorkspace),(7,Action::Mini),(13,Action::Page(Page::Locator)),(11,Action::Help),(12,Action::Pan),(8,Action::Undo),(9,Action::Redo),(10,Action::Fit)];
    for (i,a) in tools{
        toolbar_icon(&mut c,Rect{x:tx,y:23,w:22,h:26},i,a,i==3&&e.brush==Brush::Select&&!e.pan_mode||i==12&&e.pan_mode||i==7&&e.show_minimap||i==6&&e.show_workspace,&e.original_art);
        tx+=23;
        if i==2||i==5||i==13||i==11||i==9{tx+=5;}
    }
    }
    tx+=6;
    if e.players_bar(){
    for owner in 1..=8u8{
        let r=Rect{x:tx,y:24,w:23,h:24};
        c.bevel(r,e.owner==owner);c.hit(r,Action::OwnerPick(owner));
        let k=e.edit.state.mission.kingdoms.get(owner as usize-1);
        let ix=k.map(|k|k.color.saturating_sub(1)as usize).unwrap_or(owner as usize-1).min(7);
        c.fill(Rect{x:tx+4,y:28,w:15,h:15},COLORS[ix]);
        if k.is_some_and(|k|!k.active){c.fill(Rect{x:tx+4,y:39,w:15,h:2},[128,128,128,255]);}
        tx+=25;
    }
    }
    if e.brushes_bar()&&width-tx>=120{
        for (i,rad) in [0u8,1,2,3,4,8].into_iter().enumerate(){
            let r=Rect{x:tx,y:24,w:19,h:24};c.bevel(r,e.radius==rad);c.hit(r,Action::RadiusSet(rad));
            if let Some(icon)=if i<5{e.original_art.icon(30+i as u8)}else{None}{c.blit(r.x+(r.w-icon.width as i32)/2,r.y+(r.h-icon.height as i32)/2,icon);}else{let sz=3+i as i32*2;c.fill(Rect{x:tx+(19-sz)/2,y:24+(24-sz)/2,w:sz,h:sz},[0,0,0,255]);}tx+=20;
        }
    }
    if panel>0{
    c.origin_x=layout.panel_x(width);
    // White workspace tree, compact unadorned text and bottom tabs.
    c.fill(Rect{x:0,y:top,w:panel,h:height-top-status},GREY);
    c.bevel(Rect{x:2,y:top+2,w:panel-4,h:height-top-status-27},true);
    let tree_top=top+5;
    let tree_end=height-status-52;
    c.fill(Rect{x:5,y:tree_top,w:panel-24,h:tree_end-tree_top},[255,255,255,255]);
    let rows=tree_rows(e);
    let capacity=((tree_end-tree_top)/18).max(1)as usize;
    e.scroll=e.scroll.min(rows.len().saturating_sub(capacity));
    for (i,row) in rows.iter().skip(e.scroll).take(capacity).enumerate(){
        let y=tree_top+i as i32*18;let x=9+row.level*15;
        if row.active{c.fill(Rect{x:x+16,y,w:panel-x-39,h:18},[0,0,128,255]);}
        if let Some(open)=row.group{
            c.fill(Rect{x,y:y+4,w:9,h:9},[128,128,128,255]);
            c.fill(Rect{x:x+1,y:y+5,w:7,h:7},[255,255,255,255]);
            c.fill(Rect{x:x+2,y:y+8,w:5,h:1},[0,0,0,255]);
            if !open{c.fill(Rect{x:x+4,y:y+6,w:1,h:5},[0,0,0,255]);}
        }else{c.fill(Rect{x:x-10,y:y+8,w:15,h:1},[180,180,180,255]);}
        c.text(x+16,y+1,panel-x-41,&row.label,if row.active{[255,255,255]}else{BLACK});
        c.hit(Rect{x:5,y,w:panel-24,h:18},row.action);
    }
    if e.category==3&&rows.is_empty(){c.text(10,tree_top+4,panel-35,"Brak zarejestrowanych obiektów modów.",BLACK);}
    // No item proxies: original inventory items require native record support.
    let sy=tree_top;let sh=tree_end-tree_top;
    c.fill(Rect{x:panel-18,y:sy,w:15,h:sh},[220,220,220,255]);
    c.button(Rect{x:panel-18,y:sy,w:15,h:18},"^",Action::Scroll(-1),false);
    c.button(Rect{x:panel-18,y:tree_end-18,w:15,h:18},"v",Action::Scroll(1),false);
    let track=(sh-36).max(1);
    let thumb=(track*capacity as i32/rows.len().max(capacity)as i32).clamp(10.min(track),track);
    let thumb_y=sy+18+(track-thumb)*e.scroll as i32/rows.len().saturating_sub(capacity).max(1)as i32;
    c.bevel(Rect{x:panel-18,y:thumb_y,w:15,h:thumb},false);
    if thumb_y>sy+18{c.hit(Rect{x:panel-18,y:sy+18,w:15,h:thumb_y-sy-18},Action::Scroll(-(capacity.min(100)as i8)));}
    if thumb_y+thumb<tree_end-18{c.hit(Rect{x:panel-18,y:thumb_y+thumb,w:15,h:tree_end-18-thumb_y-thumb},Action::Scroll(capacity.min(100)as i8));}
    let opt=height-status-49;
    if e.category==0&&matches!(e.brush,Brush::Neutral(_)){
        c.button(Rect{x:5,y:opt,w:25,h:22},"-",Action::Amount(-500),false);
        c.text(34,opt+3,145,&format!("Ilość: {}",e.amount),BLACK);
        c.button(Rect{x:panel-32,y:opt,w:25,h:22},"+",Action::Amount(500),false);
    }else{
        c.text(8,opt+3,panel-16,&format!("{} | R:{}",label_brush(e),e.orientation),BLACK);
    }
    let tab_y=height-status-24;
    let labels=if panel<270{["Teren","Bud.","Jedn.","Przedm."]}else{["Teren","Budynki","Jednostki","Przedmioty"]};
    let mut x=2;
    for (i,label) in labels.into_iter().enumerate(){
        let cat=[0u8,2,1,3][i];
        let ww=if i==3{panel-2-x}else{(panel-4)*[47,70,75][i]/278};
        c.button(Rect{x,y:tab_y,w:ww,h:23},label,Action::Tab(cat),cat==e.category);
        x+=ww;
    }
    c.fill(Rect{x:if layout.right{0}else{panel-4},y:top,w:4,h:height-top-status},[150,150,150,255]);
    c.origin_x=0;
    }
    // Real navigation rails around the map and status at the bottom.
    c.fill(Rect{x:right,y:top,w:SCROLL,h:height-top-bottom},[224,224,224,255]);
    c.fill(Rect{x:left,y:height-bottom,w:right-left+SCROLL,h:SCROLL},[224,224,224,255]);
    let edge=e.edit.state.grid.side as f32*32.;
    let rail_w=(right-left).max(1);let rail_h=(height-top-bottom).max(1);
    let tw=(rail_w as f32*(rail_w as f32*e.scale/edge).clamp(0.06,1.))as i32;
    let th=(rail_h as f32*(rail_h as f32*e.scale/edge).clamp(0.06,1.))as i32;
    c.bevel(Rect{x:left+((rail_w-tw)as f32*(e.center.x/edge).clamp(0.,1.))as i32,y:height-bottom,w:tw,h:SCROLL},false);
    c.bevel(Rect{x:right,y:top+((rail_h-th)as f32*(-e.center.y/edge).clamp(0.,1.))as i32,w:SCROLL,h:th},false);
    if status>0{
    c.fill(Rect{x:0,y:height-status,w:width,h:status},GREY);
    c.bevel(Rect{x:1,y:height-status+2,w:width-225,h:status-4},true);
    c.text(5,height-status+5,width-236,&format!("{}{} | {} | {}",if e.dirty{"* "}else{""},match e.toolbar_hint{Some(h)=>h,None=>e.status.as_str()},label_brush(e),e.stem),BLACK);
    c.bevel(Rect{x:width-224,y:height-status+2,w:133,h:status-4},true);
    c.text(width-220,height-status+5,125,&format!("G{} {}",e.owner,e.edit.state.mission.kingdoms.get(e.owner as usize-1).map_or("?",|k|race(k.civilization))),BLACK);
    c.bevel(Rect{x:width-90,y:height-status+2,w:88,h:status-4},true);
    c.text(width-86,height-status+5,82,&e.hover_cell.map(|[x,y]|format!("{x}, {y}")).unwrap_or_default(),BLACK);
    }
    e.mini=Rect{x:0,y:0,w:0,h:0};
    if e.show_minimap{
        let r=Rect{x:(right-189).max(left),y:top+5,w:184,h:204};
        c.bevel(r,false);
        c.fill(Rect{x:r.x+2,y:r.y+2,w:r.w-4,h:19},[0,0,128,255]);
        c.text(r.x+6,r.y+3,150,"Minimapa",[255,255,255]);
        c.button(Rect{x:r.x+r.w-22,y:r.y+3,w:17,h:16},"x",Action::Mini,false);
        e.mini=Rect{x:r.x+4,y:r.y+24,w:176,h:176};
        if let Some(s)=&e.opened{
            let m=s.cells.nearest(176,176);c.blit(e.mini.x,e.mini.y,&m);
            let [x0,y0,x1,y1]=e.layout().minimap_bounds(size,e.center,e.scale,edge);
            if x1>x0&&y1>y0{
                let x=e.mini.x+(x0*175.).round()as i32;let y=e.mini.y+(y0*175.).round()as i32;
                let ww=((x1-x0)*175.).round().max(1.)as i32;let hh=((y1-y0)*175.).round().max(1.)as i32;
                for r in [Rect{x,y,w:ww,h:1},Rect{x,y:y+hh-1,w:ww,h:1},Rect{x,y,w:1,h:hh},Rect{x:x+ww-1,y,w:1,h:hh}]{c.fill(r,[255,255,255,255]);}
            }
        }
    }
    // The settings and properties are separate classic dialog-like windows,
    // leaving the workspace available after closing them.
    if matches!(e.page,Page::New|Page::Players|Page::Properties|Page::Locator){
        let dw=430;let dh=if matches!(e.page,Page::Players|Page::Locator){410}else{230};
        let dx=(width-dw)/2;let dy=(height-dh)/2;
        c.buttons.clear();
        c.bevel(Rect{x:dx,y:dy,w:dw,h:dh},false);
        c.fill(Rect{x:dx+2,y:dy+2,w:dw-4,h:22},[0,0,128,255]);
        c.text(dx+7,dy+5,dw-35,match e.page{Page::New=>"Nowa mapa",Page::Players=>"Właściwości krolestw",Page::Locator=>"Lokalizator obiektów",_=>"Właściwości obiektu"},[255,255,255]);
        c.button(Rect{x:dx+dw-23,y:dy+4,w:18,h:18},"x",Action::CloseDialog,false);
        let y=dy+35;
        match e.page{
            Page::New=>{
                c.text(dx+15,y,140,"Rozmiar mapy:",BLACK);
                c.button(Rect{x:dx+160,y:y-3,w:26,h:24},"-",Action::Size(-1),false);
                c.text(dx+195,y,150,&format!("{} x {}",newmap::SIZES[e.size_index],newmap::SIZES[e.size_index]),BLACK);
                c.button(Rect{x:dx+dw-42,y:y-3,w:26,h:24},"+",Action::Size(1),false);
                c.text(dx+15,y+35,140,"Zestaw terenu:",BLACK);
                c.button(Rect{x:dx+160,y:y+30,w:dw-176,h:26},&format!("{}   v",e.biomes[e.biome_index]),Action::Biome,false);
                c.button(Rect{x:dx+15,y:y+76,w:dw-30,h:26},"Wyczyść obiekty obecnej mapy",Action::Blank,false);
                c.button(Rect{x:dx+dw-204,y:dy+dh-38,w:88,h:26},"OK",Action::Create,false);
                c.button(Rect{x:dx+dw-108,y:dy+dh-38,w:92,h:26},"Anuluj",Action::CloseDialog,false);
            }
            Page::Players=>{
                for n in 1..=8u8{c.button(Rect{x:dx+15+(n as i32-1)*49,y,w:46,h:23},&format!("G{n}"),Action::OwnerPick(n),e.owner==n);}
                if let Some(k)=e.edit.state.mission.kingdoms.get(e.owner as usize-1){
                    let values=[(format!("Aktywny: {}",if k.active{"tak"}else{"nie"}),Action::Active),
                        (format!("Nacja: {}",race(k.civilization)),Action::Nation),(format!("Kolor: {}",k.color),Action::Color),
                        (format!("Drużyna: {}",k.team),Action::Team),(format!("Komputer: {}",if k.computer{"tak"}else{"nie"}),Action::Computer)];
                    for (i,(s,a)) in values.iter().enumerate(){c.button(Rect{x:dx+15,y:y+36+i as i32*28,w:dw-30,h:25},s,*a,false);}
                    for (i,n) in ["Złoto","Kamień","Żywność","Drewno"].iter().enumerate(){
                        let yy=y+182+i as i32*25;
                        c.text(dx+20,yy+3,230,&format!("{n}: {}",k.resources[i]),BLACK);
                        c.button(Rect{x:dx+dw-82,y:yy,w:29,h:23},"-",Action::Resource(i,-500),false);
                        c.button(Rect{x:dx+dw-47,y:yy,w:29,h:23},"+",Action::Resource(i,500),false);
                    }
                }
                c.button(Rect{x:dx+15,y:dy+dh-38,w:174,h:26},"Punkt startowy",Action::Brush(Brush::Start),false);
                c.button(Rect{x:dx+dw-108,y:dy+dh-38,w:92,h:26},"Zamknij",Action::CloseDialog,false);
            }
            Page::Locator=>{
                let mut counts=std::collections::BTreeMap::new();
                for o in &e.edit.state.mission.objects{*counts.entry(o.id).or_insert(0usize)+=1;}
                let rows=e.edit.state.mission.objects.iter().filter(|o|o.id!=0&&o.selectable()&&counts.get(&o.id)==Some(&1)).collect::<Vec<_>>();
                let last=rows.len().saturating_sub(1)/14*14;
                e.locator_offset=e.locator_offset.min(last);
                c.text(dx+15,y,dw-30,&format!("Obiekty: {} | {}–{}",rows.len(),(e.locator_offset+1).min(rows.len()),(e.locator_offset+14).min(rows.len())),BLACK);
                for (i,o) in rows.iter().skip(e.locator_offset).take(14).enumerate(){
                    let yy=y+22+i as i32*21;
                    let label=e.opened.as_ref().map(|s|s.library.class_label(o)).unwrap_or_else(||format!("Klasa {}",o.class));
                    c.button(Rect{x:dx+15,y:yy,w:dw-30,h:20},&format!("#{}  {}  G{}  ({},{})",o.id,label,o.owner,o.x,o.y),Action::Locate(o.id),e.selected==Some(o.id));
                }
                c.button(Rect{x:dx+15,y:dy+dh-38,w:88,h:26},"Poprzednie",Action::LocatorPage(-1),false);
                c.button(Rect{x:dx+110,y:dy+dh-38,w:88,h:26},"Następne",Action::LocatorPage(1),false);
                c.button(Rect{x:dx+dw-108,y:dy+dh-38,w:92,h:26},"Zamknij",Action::CloseDialog,false);
            }
            _=>{
                c.text(dx+15,y,dw-30,&info,BLACK);
                if let Some((o,s))=selected{
                    c.text(dx+15,y+32,dw-30,&format!("Klasa: {}  |  Nacja ID: {}",o.class,o.civilization),BLACK);
                    c.text(dx+15,y+55,dw-30,&format!("Sekcja grafiki: {}",s.library.image_for(o).unwrap_or_default()),BLACK);
                    c.text(dx+15,y+80,dw-30,"Właściwości tylko do odczytu w tym wydaniu.",BLACK);
                }
                c.button(Rect{x:dx+dw-108,y:dy+dh-38,w:92,h:26},"OK",Action::CloseDialog,false);
            }
        }
    }
    if let Some(i)=e.popup.filter(|_|!matches!(e.page,Page::New|Page::Players|Page::Properties|Page::Locator)){
        let items=menu_items(i);
        let x=origins[i as usize];let y=20;let ww=228;
        c.bevel(Rect{x,y,w:ww,h:items.len()as i32*23+4},false);
        for (j,(label,a)) in items.into_iter().enumerate(){
            let rr=Rect{x:x+2,y:y+2+j as i32*23,w:ww-4,h:23};
            c.fill(rr,GREY);
            if let Some((title,key))=label.split_once('\t'){
                let key_width=(c.font.measure(key) as f32/c.scale.x).ceil() as i32+1;
                c.text(rr.x+6,rr.y+3,rr.w-key_width-20,title,BLACK);
                c.text(rr.x+rr.w-key_width-8,rr.y+3,key_width,key,BLACK);
            }else{
                c.text(rr.x+6,rr.y+3,rr.w-12,label,BLACK);
            }
            c.hit(rr,a);
        }
    }
    e.buttons=c.buttons;
    let im=w.resource_mut::<Assets<Image>>().add(gpu_image(c.image));
    if let Some(mut s)=w.get_mut::<Sprite>(e.overlay.unwrap()){s.image=im.clone();s.custom_size=Some(size);}
    if let Some(old)=e.image.replace(im){w.resource_mut::<Assets<Image>>().remove(old.id());}
    e.last_size=dims;e.last_pixels=pixels;e.ui_dirty=false;
}
#[cfg(test)]
mod tests{
    #[test]
    fn editor_mouse_pan_scale_and_direction(){
        use super::{pan_delta,Vec2};
        assert_eq!(pan_delta(Vec2::new(10.,-5.),2.),Vec2::new(-20.,-10.));
        assert_eq!(pan_delta(Vec2::new(-8.,4.),0.5),Vec2::new(4.,2.));
        assert_eq!(pan_delta(Vec2::ZERO,4.),Vec2::ZERO);
    }
    #[test]
    fn editor_classic_layout_minimap_and_hit_test(){
        use super::{Layout,Vec2};
        let full=Layout::new(282,true,true);let bare=Layout::new(0,false,false);
        let size=Vec2::new(1024.,768.);
        assert!(!full.map_contains(Vec2::new(100.,100.),size));
        assert!(bare.map_contains(Vec2::new(100.,100.),size));
        assert!(!bare.map_contains(Vec2::new(1023.,100.),size));
        let center=Vec2::new(2048.,-2048.)-full.offset();
        let [x0,y0,x1,y1]=full.minimap_bounds(size,center,1.,4096.);
        assert!(x0<0.5&&x1>0.5&&y0<0.5&&y1>0.5);
        assert!(((x0+x1)/2.-0.5).abs()<0.0001);
        assert!(((y0+y1)/2.-0.5).abs()<0.0001);
        let docked=full.dock(true);
        assert_eq!(docked.map_left(),0);assert_eq!(docked.map_right(1024),726);
        assert!(docked.map_contains(Vec2::new(100.,100.),size));
        assert!(!docked.map_contains(Vec2::new(800.,100.),size));
        assert!(docked.resize_edge(Vec2::new(744.,100.),size));
        let dock_center=center+full.offset()-docked.offset();
        assert_eq!(full.minimap_bounds(size,center,1.,4096.),docked.minimap_bounds(size,dock_center,1.,4096.));
    }
    #[test]
    fn editor_classic_full_tabs_fit(){
        assert_eq!(super::PANEL,282);
        assert!(2+47+70+75+86<=super::PANEL);
        assert!(super::STATUS>=22);
        assert!(super::BOTTOM>=super::STATUS+16);
    }
}


#[cfg(test)]
mod group_ui_tests{
    use super::*;
    #[test]
    fn editor_trigger_spawn_area_selection(){
        assert_eq!(spawn_area_rect([9,2],[3,12]),[3,2,9,12]);
        assert_eq!(spawn_area_rect([9,9],[9,9]),[9,9,9,9]);
        let size=Vec2::new(640.,480.);
        let center=Vec2::new(320.,-320.);
        assert_eq!(map_cell(center,1.,size/2.,size,64),Some([10,10]));
        assert_eq!(map_cell(center,2.,size/2.+Vec2::new(32.,64.),size,64),Some([12,14]));
        let anchor=map_cell(center,1.,size/2.,size,64).unwrap();
        let resized=Vec2::new(1000.,720.);
        let end=map_cell(center,1.,resized/2.+Vec2::new(64.,96.),resized,64).unwrap();
        assert_eq!(spawn_area_rect(anchor,end),[10,10,12,13]);
        assert_eq!(map_cell(Vec2::ZERO,1.,size/2.-Vec2::new(1.,0.),size,64),None);
    }
    #[test]
    fn editor_clipboard_preview_translation(){
        let anchor=clipboard_translation([5,8]);let target=clipboard_translation([15,20]);
        let a=Vec3::new(176.,-272.,12.);let b=Vec3::new(240.,-304.,15.);
        assert_eq!((b-anchor+target)-(a-anchor+target),b-a);
        assert_eq!(tree_visual_cell([160.,-288.,32.,32.]),[5,8]);
        assert_eq!(tree_visual_cell([0.,-32.,32.,32.]),[0,0]);
    }
    #[test]
    fn editor_group_marquee_directions(){let a=Vec2::new(10.,20.);let b=Vec2::new(80.,60.);assert!(inside_rect(Vec2::new(30.,40.),a,b));assert!(inside_rect(Vec2::new(30.,40.),b,a));assert!(!inside_rect(Vec2::new(90.,40.),a,b));}
}
