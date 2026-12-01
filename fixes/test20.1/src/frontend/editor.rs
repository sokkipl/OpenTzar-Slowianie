//! First native editor view, deliberately separate from gameplay systems.
//! It uses the engine's decoded WMP, terrain meshes, sprite renderer,
//! native selection and placement checks. No external conversion/panel.
use super::{scene, gpu_image, graphics_settings};
use bevy::{
    camera::{CompositingSpace, visibility::RenderLayers},
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    render::{RenderPlugin, settings::RenderCreation},
    window::{PrimaryWindow, WindowResizeConstraints},
};
use retzar::{
    Result, assets::GameAssets, bitmap::Bitmap, font::BitmapFont,
    hpfs::Container, map::MapGrid, menu::{Menu, Selection}, paths::Locations,
    terrain::{self, Terrain},
    world::{self, MissionWorld, ObjectLibrary, editor_catalog::scene::SceneSession},
};
use std::{fs, io, path::{Path, PathBuf}, sync::Arc};

const BAR_W: usize = 760;
const BAR_H: usize = 64;

#[derive(Resource)]
struct Editor {
    assets: Arc<GameAssets>,
    grid: MapGrid,
    biome: String,
    edit: SceneSession,
    font: BitmapFont,
    opened: Option<scene::Scene>,
    pending: Option<scene::PreparedScene>,
    camera: Option<Entity>,
    bar: Option<Entity>,
    marker: Option<Entity>,
    bar_image: Option<Handle<Image>>,
    rendered_text: String,
    selected: Option<u16>,
    status: String,
    center: Vec2,
    scale: f32,
    output: PathBuf,
    source_root: PathBuf,
    stem: String,
    dirty: bool,
}

fn prepare(e: &Editor) -> Result<scene::PreparedScene> {
    let mut terrain = Terrain::load(&e.assets, &e.biome)?;
    terrain.prepare(&e.grid)?;
    let batches = retzar::scene::batches(&e.grid, &terrain)?;
    let cells = terrain.minimap(&e.grid)?;
    let library = ObjectLibrary::load(&e.assets, &terrain.biome)?;
    let mission = e.edit.mission();
    let mut objects = e.edit.render(&e.assets, &library)?;
    world::add_cliffs(&e.assets, &e.grid, &terrain.biome, &mut objects)?;
    world::add_trees(&e.assets, &e.grid, &terrain.biome, &mut objects)?;
    if !objects.missing.is_empty() {
        return Err(format!("Brak grafik: {}", objects.missing.join("; ")).into());
    }
    Ok(scene::PreparedScene {
        grid: e.grid.clone(), side: e.grid.side, source_entries: Default::default(),
        restored: None, environment: super::environment::Art::load(&e.assets)?,
        // A placeholder selection is never consumed by gameplay: this app
        // does not install FrontendPlugin or any simulation system.
        selection: Selection::Random { side: e.grid.side, seed: 0 },
        scenario_id: None, title: e.stem.clone(), description: String::new(),
        biome: terrain.biome, selection_color: terrain.selection,
        sheets: terrain.sheets, batches, cells, mission, library, objects,
        portraits: Default::default(),
    })
}

pub(crate) fn run(locations: &Locations, path: &Path) -> Result<()> {
    if !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("wmp")) {
        return Err("Edytor DEV01 otwiera pliki WMP".into());
    }
    if fs::metadata(path)?.len() > 512*1024*1024 {
        return Err("Mapa przekracza limit edytora".into());
    }
    let raw = fs::read(path)?;
    let c = Container::from_bytes(raw.clone())?;
    let mut headers = c.entries.iter().filter(|x| x.name.to_ascii_lowercase().ends_with(".header"));
    let header = headers.next().ok_or("Brak naglowka mapy")?.name.clone();
    if headers.next().is_some() { return Err("DEV01: tylko pojedyncze mapy WMP".into()); }
    let grid = MapGrid::read(&c, &header)?;
    let biome = terrain::biome_of(&c.get(&header)?)?;
    let mission = MissionWorld::read_original(&c, &grid)?;
    let edit = SceneSession::open(&raw, mission, &grid)?;
    // Read the same language/settings as the regular game.
    let menu = Menu::new(&locations.source, &locations.root)?;
    let assets = Arc::new(GameAssets::open_in(&locations.source, retzar::lang::current())?);
    let font = BitmapFont::decode(&assets.get("LOCAL/FONTS/ARIAL14B_AA.FNT")?)?;
    let first = edit.mission().objects.iter().find(|o| o.selectable())
        .map(|o| Vec2::new(o.x as f32*32.+16., -(o.y as f32*32.+16.)))
        .unwrap_or(Vec2::new(grid.side as f32*16., -(grid.side as f32*16.)));
    let mut e = Editor {
        assets, grid, biome, edit, font, opened: None, pending: None,
        camera: None, bar: None, marker: None, bar_image: None,
        rendered_text: String::new(), selected: None,
        status: "DEV01: LPM wybierz, PPM przenies. Strzalki: kamera.".into(),
        center:first, scale:1., output:locations.root.join("editor-maps"),
        source_root:fs::canonicalize(&locations.source)?,
        stem:path.file_stem().and_then(|s|s.to_str()).unwrap_or("mapa").to_owned(), dirty:false,
    };
    e.pending = Some(prepare(&e)?);
    let mut window = Window {
        title:"OpenTzar - Edytor map DEV01".into(),
        resizable:true, resize_constraints:WindowResizeConstraints {
            min_width:800.,min_height:600.,..default()
        }, ..default()
    };
    super::window_settings(&mut window,&menu.settings);
    let graphics=graphics_settings()?;
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025,0.018,0.012)))
        .add_plugins(DefaultPlugins
            .set(WindowPlugin{primary_window:Some(window),..default()})
            .set(ImagePlugin::default_nearest())
            .set(RenderPlugin{render_creation:RenderCreation::Automatic(Box::new(graphics)),..default()}))
        .insert_resource(e)
        .add_systems(Startup, setup)
        .add_systems(Update, update)
        .run();
    Ok(())
}

fn setup(w:&mut World) {
    w.resource_scope(|w,mut e:Mut<Editor>| {
        let e=&mut *e;
        let camera=w.spawn((Camera2d,bevy::core_pipeline::tonemapping::Tonemapping::None,
            Msaa::Off,CompositingSpace::Srgb,RenderLayers::layer(1),
            Transform::from_xyz(e.center.x,e.center.y,0.))).id();
        w.spawn((Camera2d,bevy::core_pipeline::tonemapping::Tonemapping::None,
            Camera{order:1,clear_color:ClearColorConfig::None,..default()},
            Msaa::Off,CompositingSpace::Srgb,RenderLayers::layer(2)));
        let bar=w.spawn((Sprite::from_color(Color::WHITE,Vec2::new(BAR_W as f32,BAR_H as f32)),
            Transform::from_xyz(0.,0.,1.),RenderLayers::layer(2))).id();
        let marker=w.spawn((Sprite::from_color(Color::srgba(0.2,0.9,0.3,0.25),Vec2::splat(32.)),
            Transform::from_xyz(0.,0.,450.),Visibility::Hidden,RenderLayers::layer(1))).id();
        e.camera=Some(camera);e.bar=Some(bar);e.marker=Some(marker);
        if let Some(p)=e.pending.take(){ e.opened=Some(scene::install(w,p)); }
    });
}

fn rebuild(w:&mut World,e:&mut Editor)->Result<()> {
    // Do CPU preparation before releasing the previously displayed scene.
    let next=prepare(e)?;
    if let Some(old)=e.opened.take(){scene::release(w,old);}
    e.opened=Some(scene::install(w,next));
    Ok(())
}

fn save_map(e:&Editor)->Result<PathBuf>{
    // Never write into the original installation, even if --root points there.
    let parent=e.output.parent().ok_or("Brak katalogu zapisu")?;
    if fs::canonicalize(parent)?.starts_with(&e.source_root) {
        return Err("Katalog zapisu nalezy do oryginalnej instalacji".into());
    }
    fs::create_dir_all(&e.output)?;
    if fs::canonicalize(&e.output)?.starts_with(&e.source_root){
        return Err("Katalog zapisu prowadzi do oryginalnej instalacji".into());
    }
    let target=(1..=9999).map(|i|e.output.join(format!("{}-OT-{i:04}.wmp",e.stem)))
        .find(|p|!p.exists()).ok_or("Brak wolnej nazwy kopii")?;
    let expected=e.edit.mission();
    e.edit.save_as(&target,|data|{
        let check=(||->Result<()>{
            let c=Container::from_bytes(data.to_vec())?;
            let grid=MapGrid::read(&c,&format!("{}.header",e.grid.name))?;
            if grid.side!=e.grid.side||grid.cells!=e.grid.cells{
                return Err("Zmieniono teren mapy".into());
            }
            let m=MissionWorld::read_original(&c,&grid)?;
            if m.objects.len()!=expected.objects.len() ||
                m.objects.iter().zip(&expected.objects).any(|(a,b)|
                    (a.id,a.class,a.owner,a.civilization,a.x,a.y)!=(b.id,b.class,b.owner,b.civilization,b.x,b.y)){
                return Err("Zapisane obiekty nie zgadzaja sie z edytorem".into());
            }
            Ok(())
        })();
        check.map_err(|err|io::Error::new(io::ErrorKind::InvalidData,err.to_string()))
    })?;
    Ok(target)
}

#[derive(Clone,Copy)]
enum Action{Save,Undo,Redo,Fit}
fn action(w:&mut World,e:&mut Editor,a:Action){
    match a {
        Action::Save=>match save_map(e){
            Ok(p)=>{e.status=format!("Zapisano: {}",p.display());e.dirty=false;}
            Err(err)=>e.status=format!("Blad zapisu: {err}"),
        },
        Action::Undo|Action::Redo=>{
            let undo=matches!(a,Action::Undo);
            let changed=if undo {e.edit.undo()}else{e.edit.redo()};
            if changed{
                match rebuild(w,e){
                    Ok(())=>{e.status=if undo{"Cofnieto".into()}else{"Ponowiono".into()};e.dirty=true;}
                    Err(err)=>{if undo{e.edit.redo();}else{e.edit.undo();}e.status=format!("Blad obrazu: {err}");}
                }
            }
        },
        Action::Fit=>{
            e.center=Vec2::new(e.grid.side as f32*16.,-(e.grid.side as f32*16.));
            e.scale=(e.grid.side as f32*32./520.).clamp(0.5,64.);
        }
    }
}

fn update(w:&mut World){
    let (size,cursor)={
        let mut q=w.query_filtered::<&Window,With<PrimaryWindow>>();
        let Ok(win)=q.single(w) else{return};
        (Vec2::new(win.width(),win.height()),win.cursor_position())
    };
    if size.x<=0.||size.y<=0.{return}
    let (left,right,save,undo,redo,fit,pan)={
        let mouse=w.resource::<ButtonInput<MouseButton>>();
        let keys=w.resource::<ButtonInput<KeyCode>>();
        let ctrl=keys.pressed(KeyCode::ControlLeft)||keys.pressed(KeyCode::ControlRight);
        let x=keys.pressed(KeyCode::ArrowRight) as i32-keys.pressed(KeyCode::ArrowLeft) as i32;
        let y=keys.pressed(KeyCode::ArrowUp) as i32-keys.pressed(KeyCode::ArrowDown) as i32;
        (mouse.just_pressed(MouseButton::Left),mouse.just_pressed(MouseButton::Right),
         ctrl&&keys.just_pressed(KeyCode::KeyS),ctrl&&keys.just_pressed(KeyCode::KeyZ),
         ctrl&&keys.just_pressed(KeyCode::KeyY),keys.just_pressed(KeyCode::Home),Vec2::new(x as f32,y as f32))
    };
    let scroll=w.resource::<AccumulatedMouseScroll>().delta.y;
    let dt=w.resource::<Time>().delta_secs().min(0.1);
    w.resource_scope(|w,mut e:Mut<Editor>|{
        let e=&mut *e;
        if save{action(w,e,Action::Save);}
        else if undo{action(w,e,Action::Undo);}
        else if redo{action(w,e,Action::Redo);}
        else if fit{action(w,e,Action::Fit);}
        let speed=450.*dt*e.scale;
        e.center+=pan*speed;
        if scroll!=0.{e.scale=(e.scale*1.15f32.powf(-scroll.clamp(-4.,4.))).clamp(0.5,64.);}
        let edge=e.grid.side as f32*32.;
        e.center=e.center.clamp(Vec2::new(0.,-edge),Vec2::new(edge,0.));
        if let Some(p)=cursor{
            let bx=p.x-(size.x-BAR_W as f32)/2.;
            if p.y<BAR_H as f32{
                if left && p.y<29.{
                    let a=match bx as i32{8..=116=>Some(Action::Save),126..=242=>Some(Action::Undo),
                        252..=368=>Some(Action::Redo),378..=510=>Some(Action::Fit),_=>None};
                    if let Some(a)=a{action(w,e,a);}
                }
            }else{
                let point=e.center+Vec2::new(p.x-size.x/2.,size.y/2.-p.y)*e.scale;
                if left {
                    e.selected=e.opened.as_ref().and_then(|s|{
                        retzar::selection::pointed(&s.mission,&s.library,&s.visuals,[point.x,point.y],
                            |_,o|o.id!=0&&o.selectable()).and_then(|i|s.mission.objects.get(i).map(|o|o.id))
                    });
                }else if right {
                    if let Some(id)=e.selected{
                        let x=(point.x/32.).floor();let y=(-point.y/32.).floor();
                        if x>=0.&&y>=0.&&x<e.grid.side as f32&&y<e.grid.side as f32{
                            let mut result:std::result::Result<(),&'static str>=Err("Brak sceny");
                            if let Some(s)=e.opened.as_ref(){
                                let script=&s.mission.script;
                                let safe=!s.mission.campaign && script.events.is_empty() &&
                                    script.actions.is_empty() && script.rules.is_empty() &&
                                    s.mission.conversations.is_empty();
                                // Keep scripted/named objects untouched in DEV01.
                                result=e.edit.move_object(id,[x as u16,y as u16],&e.grid,&s.library,
                                    |o|safe&&o.name.is_empty()&&o.selectable());
                            }
                            match result{
                                Ok(())=>{
                                    match rebuild(w,e){
                                        Ok(())=>{e.dirty=true;e.status="Przeniesiono obiekt".into();}
                                        Err(err)=>{e.edit.undo();e.status=format!("Blad obrazu: {err}");}
                                    }
                                },
                                Err(err)=>e.status=format!("Ruch odrzucony: {err}"),
                            }
                        }
                    }
                }
            }
        }
        let cam=e.camera.unwrap();
        if let Some(mut t)=w.get_mut::<Transform>(cam){t.translation.x=e.center.x;t.translation.y=e.center.y;}
        if let Some(mut p)=w.get_mut::<Projection>(cam){
            if let Projection::Orthographic(p)=&mut *p{p.scale=e.scale;}
        }
        refresh_ui(w,e,size);
    });
}

fn refresh_ui(w:&mut World,e:&mut Editor,size:Vec2){
    let selected=e.opened.as_ref().and_then(|s|s.mission.objects.iter()
        .find(|o|Some(o.id)==e.selected).map(|o|(o,s)));
    let mut line=String::from("Brak zaznaczenia");
    let mark=e.marker.unwrap();
    if let Some((o,s))=selected{
        line=format!("{} #{} | gracz {} | nacja {} | {},{}",s.library.class_label(o),o.id,o.owner,o.civilization,o.x,o.y);
        let [fw,fh]=if o.building(){s.library.cell_footprint(o)}else{world::unit_cells(o.class)};
        let sz=Vec2::new(fw as f32*32.,fh as f32*32.);
        if let Some(mut sprite)=w.get_mut::<Sprite>(mark){sprite.custom_size=Some(sz);}
        if let Some(mut t)=w.get_mut::<Transform>(mark){
            t.translation.x=o.x as f32*32.+sz.x/2.;t.translation.y=-(o.y as f32*32.+sz.y/2.);
        }
        if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Visible;}
    }else if let Some(mut v)=w.get_mut::<Visibility>(mark){*v=Visibility::Hidden;}
    let text=format!("{line} | {} | {}",if e.dirty{"Niezapisane"}else{"Zapisane / bez zmian"},e.status);
    let bar=e.bar.unwrap();
    if let Some(mut t)=w.get_mut::<Transform>(bar){t.translation.y=size.y/2.-BAR_H as f32/2.;}
    if text==e.rendered_text{return}
    let mut rgba=vec![0;BAR_W*BAR_H*4];
    for px in rgba.chunks_exact_mut(4){px.copy_from_slice(&[50,43,35,255]);}
    for (x,label) in [(12,"Zapisz kopie"),(130,"Cofnij"),(256,"Ponow"),(382,"Cala mapa")]{
        e.font.draw(&mut rgba,BAR_W,BAR_H,label,x,5,[242,215,153]);
    }
    e.font.draw(&mut rgba,BAR_W,BAR_H,&line,12,30,[228,228,228]);
    let status=if e.dirty{format!("* {}",e.status)}else{e.status.clone()};
    e.font.draw(&mut rgba,BAR_W,BAR_H,&status,12,46,[222,206,173]);
    let image=w.resource_mut::<Assets<Image>>().add(gpu_image(Bitmap{width:BAR_W as u32,height:BAR_H as u32,rgba}));
    if let Some(mut sprite)=w.get_mut::<Sprite>(bar){sprite.image=image.clone();}
    if let Some(old)=e.bar_image.replace(image){w.resource_mut::<Assets<Image>>().remove(old.id());}
    e.rendered_text=text;
}
