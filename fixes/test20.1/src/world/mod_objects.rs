//! Both the game and editor resolve native scenery by the picture key in WMP.
use crate::{Result, assets::Ini, bitmap::Bitmap};
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path, sync::OnceLock};

#[derive(Deserialize)]
struct Manifest { id: String, #[serde(default = "first_epoch")] data_epoch: u32, #[serde(default)] objects: Vec<Definition>, #[serde(default)] nations: Vec<NationDef> }
#[derive(Deserialize)]
struct NationDef {
    id: String,
    slot: u8,
    label: String,
    // The mod explicitly selects an existing ruleset and the native classes it supports.
    ruleset: u8,
    classes: Vec<String>,
}
pub struct Nation {
    pub key: String,
    pub mod_id: String,
    pub label: String,
    pub ruleset: u8,
    pub classes: std::collections::BTreeSet<usize>,
}
fn first_epoch() -> u32 { 1 }
#[derive(Deserialize)]
struct Definition { id: String, label: String, hotspot: [i32; 2] }

pub struct Object {
    pub key: String,
    pub label: String,
    hotspot: [i32; 2],
    bitmap: Vec<u8>,
}
#[derive(Default)]
pub struct Registry { pub nations: BTreeMap<u8,Nation>, pub(super) epochs: BTreeMap<String, u32>, pub objects: Vec<Object>, indices: BTreeMap<String,usize> }
static ACTIVE: OnceLock<Registry> = OnceLock::new();

pub fn active()-> &'static Registry {
    static EMPTY: OnceLock<Registry> = OnceLock::new();
    ACTIVE.get().unwrap_or_else(|| EMPTY.get_or_init(Registry::default))
}
/// Resolve a WMP Spawn civilization without silently substituting Europe.
/// WMP 0 means the historical European block, independent of the owner.
/// Registered additional nations must explicitly support the class.
pub fn scripted_spawn_civilization(class:usize, civilization:u8)->Option<u8>{
    resolve_spawn_civilization(active(),class,civilization)
}
fn resolve_spawn_civilization(registry:&Registry,class:usize,civilization:u8)->Option<u8>{
    if class>=crate::world::CLASSES.len(){return None;}
    match civilization{
        0=>Some(1),
        1..=3=>Some(civilization),
        crate::world::SLAVS=>Some(civilization),
        id=>registry.nations.get(&id).filter(|n|n.classes.contains(&class)).map(|_|id),
    }
}
#[cfg(test)]
mod editor_spawn_civilization_tests{
    use super::*;
    #[test]
    fn editor_trigger_spawn_civilization_registry(){
        let mut registry=Registry::default();
        let peon=crate::world::class::PEON;
        registry.nations.insert(17,Nation{key:"survey.nation".into(),mod_id:"survey".into(),label:"Survey".into(),ruleset:1,classes:[peon].into_iter().collect()});
        for id in 1..=3{assert_eq!(resolve_spawn_civilization(&registry,peon,id),Some(id));}
        assert_eq!(resolve_spawn_civilization(&registry,peon,0),Some(1));
        assert_eq!(resolve_spawn_civilization(&registry,peon,crate::world::SLAVS),Some(crate::world::SLAVS));
        assert_eq!(resolve_spawn_civilization(&registry,peon,17),Some(17));
        assert_eq!(resolve_spawn_civilization(&registry,crate::world::class::CASTLE,17),None);
        assert_eq!(resolve_spawn_civilization(&registry,peon,18),None);
        assert_eq!(resolve_spawn_civilization(&registry,usize::MAX,17),None);
    }
}

fn token(value:&str)->bool{
    !value.is_empty() && value.bytes().all(|c|c.is_ascii_lowercase() || c.is_ascii_digit())
}
pub fn initialize(root:&Path)->Result<()> {
    let mut registry=Registry::default();
    let dirs=match fs::read_dir(root.join("Mods")){
        Ok(dirs)=>Some(dirs),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,
        Err(e)=>return Err(e.into()),
    };
    let mut paths=Vec::new();
    for entry in dirs.into_iter().flatten(){
        let entry=entry?;
        if entry.file_type()?.is_dir(){paths.push(entry.path());}
    }
    paths.sort();
    for path in paths{
        let file=path.join("scenery.json");
        if !file.try_exists()?{continue}
        let manifest:Manifest=serde_json::from_slice(&fs::read(&file)?)
            .map_err(|err|format!("{}: {err}",file.display()))?;
        if !token(&manifest.id){return Err(format!("Niepoprawny ID moda: {}",manifest.id).into());}
        if manifest.data_epoch == 0 || registry.epochs.insert(manifest.id.clone(), manifest.data_epoch).is_some() {
            return Err(format!("Powtórzony identyfikator moda lub niepoprawna wersja danych: {}", manifest.id).into());
        }
        let mut ids = std::collections::BTreeSet::new();
        for nation in manifest.nations {
            let key = format!("{}:{}", manifest.id, nation.id);
            if !token(&nation.id) || !ids.insert(key.clone()) || !(5..255).contains(&nation.slot)
                || !(1..=3).contains(&nation.ruleset) || nation.label.trim().is_empty() || nation.classes.is_empty() {
                return Err(format!("Nieprawidłowa definicja nacji: {key}").into());
            }
            let mut classes = std::collections::BTreeSet::new();
            for name in nation.classes {
                let id = super::CLASSES.iter().position(|s| *s == name)
                    .ok_or_else(||format!("Nieznana klasa {name} nacji {key}"))?;
                if !classes.insert(id) || name.starts_with("not used") || id == super::class::NONE {
                    return Err(format!("Powtórzona lub zastrzeżona klasa {name} nacji {key}").into());
                }
            }
            if registry.nations.insert(nation.slot, Nation { key, mod_id: manifest.id.clone(),
                label: nation.label, ruleset: nation.ruleset, classes }).is_some() {
                return Err(format!("Konflikt identyfikatora WMP nacji: {}", nation.slot).into());
            }
        }
        for def in manifest.objects{
            let key=format!("otm_{}_{}",manifest.id,def.id);
            if !token(&def.id)||key.len()>31||def.label.trim().is_empty(){
                return Err(format!("Niepoprawna definicja obiektu: {key}").into());
            }
            if registry.indices.insert(key.clone(),registry.objects.len()).is_some(){
                return Err(format!("Powtórzony ID obiektu: {key}").into());
            }
            let file=path.join(format!("{}.bmp",def.id));
            let bitmap=fs::read(&file).map_err(|err|format!("{}: {err}",file.display()))?;
            Bitmap::decode(&bitmap,true).map_err(|err|format!("{}: {err}",file.display()))?;
            registry.objects.push(Object{key,label:def.label,hotspot:def.hotspot,bitmap});
        }
    }
    ACTIVE.set(registry).map_err(|_|"Rejestr modów jest już załadowany".into())
}
impl Registry {
    pub fn image(&self,name:&str)->Option<&[u8]>{
        let name=crate::archive::key(name);
        let key=name.strip_prefix("IMAGES/OTMOD/")?.strip_suffix(".BMP")?.to_ascii_lowercase();
        Some(&self.objects[*self.indices.get(&key)?].bitmap)
    }
    pub fn validate(&self,key:&str)->Result<()>{
        if key.starts_with("otm_") && !self.indices.contains_key(key){
            return Err(format!("Brak moda lub definicji obiektu wymaganej przez mapę: {key}").into());
        }
        Ok(())
    }
    pub fn register_images(&self,images:&mut Ini)->Result<()>{
        for o in &self.objects{
            if images.get(&o.key,"image").is_some(){return Err(format!("Konflikt grafiki: {}",o.key).into());}
            images.set(&o.key,"image",format!("otmod/{}.bmp",o.key));
            images.set(&o.key,"hotspot",format!("{},{}",o.hotspot[0],o.hotspot[1]));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{assets::GameAssets, game, menu::Selection, scenario::ScenarioCatalog,
        world::{ObjectLibrary,editor_catalog::{newmap,workspace::{Edit,Workspace}}}};
    const KEY:&str="otm_survey_marker";

    #[test]
    fn editor_mod_wmp_roundtrip(){
        let profile=std::env::var_os("OT_WMP_TEST_PROFILE").map(std::path::PathBuf::from);
        if let Some(path)=profile{
            initialize(&path).unwrap();
            let map_path=path.join("editor-maps/Survey.wmp");
            let raw=fs::read(&map_path).unwrap();
            let failure = std::env::var("OT_EXPECT_MOD_ERROR").unwrap_or_default();
            // Exercise retries in one process before the game loads the same file.
            for _ in 0..2 {
                let reopened=Workspace::open(raw.clone());
                if failure.is_empty(){
                    assert_eq!(reopened.unwrap().state.mission.objects[0].custom_image,KEY);
                }else{
                    assert!(reopened.err().unwrap().to_string().contains("survey"));
                }
                assert!(Workspace::open(Vec::new()).is_err());
            }
            let editor=Workspace::open(raw.clone());
            let mut catalog=ScenarioCatalog::default();
            catalog.append_editor_maps(&path);
            assert_eq!(catalog.missions.len(),1);
            let assets=GameAssets::open(&path.join("fixture-source")).unwrap();
            let selected=Selection::Scenario{campaign:None,mission:0};
            let opened=game::open(&assets,&selected,catalog.missions.pop(),None);
            if failure.is_empty(){
                let editor=editor.unwrap();
                let game=opened.unwrap();
                for mission in [&editor.state.mission,&game.mission]{
                    assert_eq!(mission.objects.len(),7);
                    assert_eq!(mission.objects[6].civilization,17);
                    for (i,nation) in [1u8,2,3,4].into_iter().enumerate(){
                        let worker=&mission.objects[i+1];
                        assert_eq!(worker.flags & super::super::wmp_compat::DEFAULT_STATS, super::super::wmp_compat::DEFAULT_STATS);
                        assert_eq!(worker.data[26],255);
                        assert_eq!((worker.class,worker.owner,worker.civilization,worker.data[13]),(crate::world::class::PEON,1,nation,nation));
                    }
                    let castle=&mission.objects[5];
                    assert_eq!((castle.class,castle.owner,castle.civilization),(crate::world::class::CASTLE,1,4));
                    let obj=&mission.objects[0];
                    assert_eq!(obj.custom_image,KEY);
                    assert_eq!([obj.x,obj.y],[15,15]);
                }
            }else{
                for error in [editor.err().unwrap(),opened.err().unwrap()]{
                    assert!(error.to_string().contains("survey"),"{error}");
                    assert!(error.to_string().contains(&failure),"{error}");
                }
            }
            assert_eq!(raw,fs::read(map_path).unwrap());
            return;
        }
        let path=std::env::temp_dir().join(format!("opentzar-wmp-test-{}",std::process::id()));
        fs::create_dir(&path).unwrap();
        let mods=path.join("Mods/Survey");
        fs::create_dir_all(&mods).unwrap();
        for name in ["marker.bmp","scenery.json"]{
            fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/survey-profile/Mods/Survey").join(name),mods.join(name)).unwrap();
        }
        fs::create_dir_all(path.join("fixture-source/DATA")).unwrap();
        fs::write(path.join("fixture-source/DATA/fixture.ini"),b"[fixture]").unwrap();
        fs::create_dir(path.join("editor-maps")).unwrap();
        initialize(&path).unwrap();
        let mut images=Ini::default();
        active().register_images(&mut images).unwrap();
        assert!(active().image("IMAGES/OTMOD/OTM_SURVEY_MARKER.BMP").is_some());
        // Minimal attribute rows exercise the actual constructor. The user checks artwork in GOG.
        let data=path.join("fixture-source/DATA");
        fs::write(data.join("COMM UNITS.TXT"),b"UNIT\tCLASS\tHEALTH\nworker\tpeon\t40\n").unwrap();
        fs::write(data.join("COMM BUILDINGS.TXT"),b"BUILDING\tCLASS\tHEALTH\ncastle\tcastle\t900\n").unwrap();
        let assets=GameAssets::open(&path.join("fixture-source")).unwrap();
        let attributes=crate::simulation::AttributeCatalog::load(&assets).unwrap();
        let objects=["peon","castle"].into_iter().map(|key|
            (key.to_owned(),Ini::parse(b"[comm]\nimage=fixture\n[general]\nteren=1\n"))).collect();
        let lib=ObjectLibrary{images,icons:Ini::default(),sounds:Ini::default(),locale:Ini::default(),
            attributes,objects,trunks:0,shrubs:0,masks:Default::default(),
            frames:Default::default(),footprints:Default::default()};
        let mut map=Workspace::open(newmap::create(64,"grass").unwrap()).unwrap();
        let proposal=map.propose(Edit::Scenery{index:0,cell:[15,15]},&lib).unwrap();
        map.commit(proposal.state);
        assert_eq!(lib.final_image(&map.state.mission.objects[0]).as_deref(),Some(KEY));
        for nation in 1..=4{
            let edit=Edit::Place{owner:1,nation,class_id:crate::world::class::PEON,cell:[17+2*nation as u16,16],orientation:0};
            let next=map.propose(edit,&lib).unwrap();
            map.commit(next.state);
        }
        let castle=map.propose(Edit::Place{owner:1,nation:4,class_id:crate::world::class::CASTLE,cell:[20,21],orientation:0},&lib).unwrap();
        map.commit(castle.state);
        assert!(crate::world::editor_catalog::selectable_nations().contains(&17));
        let surveyor=map.propose(Edit::Place{owner:1,nation:17,class_id:crate::world::class::PEON,cell:[30,28],orientation:0},&lib).unwrap();
        map.commit(surveyor.state);
        let file=path.join("editor-maps/Survey.wmp");
        map.save_as(&file).unwrap();
        let manifest_path = mods.join("scenery.json");
        let original_manifest = fs::read(&manifest_path).unwrap();
        for (mode,failure) in [("installed",""),("incompatible","Niezgodny mod"),("missing","Brak moda"),("restored","")]{
            let outside=path.join("disabled-survey");
            match mode{
                "incompatible"=>{
                    let mut updated: serde_json::Value=serde_json::from_slice(&original_manifest).unwrap();
                    updated["data_epoch"]=2.into();
                    fs::write(&manifest_path,serde_json::to_vec(&updated).unwrap()).unwrap();
                }
                "missing"=>fs::rename(&mods,&outside).unwrap(),
                "restored"=>{
                    fs::rename(&outside,&mods).unwrap();
                    fs::write(&manifest_path,&original_manifest).unwrap();
                }
                _=>(),
            }
            let result=std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact","world::mod_objects::tests::editor_mod_wmp_roundtrip"])
                .env("OT_WMP_TEST_PROFILE",&path).env("OT_EXPECT_MOD_ERROR",failure).output().unwrap();
            assert!(result.status.success(),"{} {}",String::from_utf8_lossy(&result.stdout),String::from_utf8_lossy(&result.stderr));
            println!("{mode}: editor and game scenario reader OK");
        }
        if let Some(dest)=std::env::var_os("OT_WMP_TEST_COPY"){fs::copy(file,dest).unwrap();}
        fs::remove_dir_all(path).unwrap();
    }
}
