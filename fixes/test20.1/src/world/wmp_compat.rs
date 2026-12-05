//! Embedded at the WMP root. Absence means the original, unversioned layout.
use crate::{Result, hpfs::Container};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use super::{MissionWorld, mod_objects::Registry};

pub const DEFAULT_STATS: u32 = 0x40 | 0x80 | 0x100 | 0x200 | 0x800;
pub const MEMBER: &str = "opentzar.compat.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    format: u32,
    // Data epochs change only when existing content becomes incompatible.
    required_mods: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    nations: BTreeMap<u8,String>,
}
impl Requirements {
    pub fn read(container: &Container, registry: &Registry) -> Result<Self> {
        let mut entries = container.entries.iter().filter(|e| e.name.eq_ignore_ascii_case(MEMBER));
        let Some(entry) = entries.next() else {
            return Ok(Self { format: 1, required_mods: BTreeMap::new(), nations: BTreeMap::new() });
        };
        if entries.next().is_some() || entry.size > 65536 {
            return Err("Nieprawidłowy manifest zgodności mapy".into());
        }
        let data = container.read(entry.inode)?;
        let manifest: Self = serde_json::from_slice(&data)
            .map_err(|e| format!("Nieczytelny manifest zgodności mapy: {e}"))?;
        if manifest.format != 1 {
            return Err(format!("Nieobsługiwana wersja rozszerzeń WMP: {}", manifest.format).into());
        }
        for (id, epoch) in &manifest.required_mods {
            match registry.epochs.get(id) {
                None => return Err(format!("Brak moda wymaganego przez mapę: {id} (wersja danych {epoch})").into()),
                Some(found) if found != epoch => return Err(format!(
                    "Niezgodny mod {id}: mapa wymaga wersji danych {epoch}, zainstalowano {found}").into()),
                _ => (),
            }
        }
        for (slot, key) in &manifest.nations {
            if registry.nations.get(slot).is_none_or(|n| &n.key != key) {
                return Err(format!("Mapa wymaga nacji {key} pod ID {slot}").into());
            }
        }
        Ok(manifest)
    }
    // Scripted reinforcements can reference a nation that has no initial
    // kingdom or object on the map. Preserve that dependency as well.
    fn require_nation(&mut self, slot: u8, registry: &Registry) -> Result<()> {
        if let Some(nation) = registry.nations.get(&slot) {
            let epoch = registry.epochs.get(&nation.mod_id).ok_or("Brak wersji danych moda nacji")?;
            self.nations.insert(slot, nation.key.clone());
            self.required_mods.insert(nation.mod_id.clone(), *epoch);
        }
        Ok(())
    }
    pub fn with_objects(mut self, mission: &MissionWorld, registry: &Registry) -> Result<Vec<u8>> {
        for slot in mission.kingdoms.iter().map(|k|k.civilization)
            .chain(mission.objects.iter().map(|o|o.civilization))
            .chain(mission.script.actions.iter().filter_map(|action| {
                match &action.value {
                    crate::script::Action::Spawn { civilization, .. } => Some(*civilization),
                    _ => None,
                }
            })) {
            self.require_nation(slot, registry)?;
        }
        for object in &mission.objects {
            if let Some(key) = object.custom_image.strip_prefix("otm_") {
                registry.validate(&object.custom_image)?;
                let (id, _) = key.split_once('_').ok_or("Nieprawidłowy klucz scenerii")?;
                self.required_mods.insert(id.to_owned(), registry.epochs[id]);
            }
        }
        Ok(serde_json::to_vec(&self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::editor_catalog::hpfs::{fixture, read, set_root_member};

    #[test]
    fn editor_trigger_spawn_dependency_manifest() {
        let mut registry = Registry::default();
        registry.epochs.insert("survey".into(), 2);
        registry.nations.insert(17, super::super::mod_objects::Nation {
            key: "survey.nation".into(), mod_id: "survey".into(), label: "Survey".into(),
            ruleset: 1, classes: [crate::world::class::PEON].into_iter().collect(),
        });
        let source = fixture(&[(b"unknown", &[0,255,37])]);
        let container = Container::from_bytes(source.clone()).unwrap();
        let mut requirements = Requirements::read(&container, &registry).unwrap();
        requirements.require_nation(17, &registry).unwrap();
        requirements.require_nation(1, &registry).unwrap();
        assert_eq!(requirements.nations.len(), 1);
        assert_eq!(requirements.nations[&17], "survey.nation");
        assert_eq!(requirements.required_mods["survey"], 2);
        let saved = set_root_member(&source, MEMBER, serde_json::to_vec(&requirements).unwrap()).unwrap();
        let saved = Container::from_bytes(saved).unwrap();
        assert!(Requirements::read(&saved, &registry).is_ok());
        assert!(Requirements::read(&saved, &Registry::default()).is_err());
        registry.epochs.insert("survey".into(), 3);
        assert!(Requirements::read(&saved, &registry).is_err());
    }

    // Exercise the real collector with a parsed native WMP action, not just
    // require_nation in isolation. No initial kingdom or object uses slot 17.
    #[test]
    fn editor_trigger_spawn_only_mod_dependency() {
        use crate::world::editor_catalog::{newmap, workspace::Workspace, triggers::{self,Trigger,TriggerWhen,TriggerAction}};
        use crate::script::{self,Script,Action};
        let raw=newmap::create(64,"grass").unwrap();
        let workspace=Workspace::open(raw.clone()).unwrap();
        let mut mission=workspace.state.mission.clone();
        let mut registry=Registry::default();
        registry.epochs.insert("survey".into(),2);
        registry.nations.insert(17,super::super::mod_objects::Nation{
            key:"survey:nation".into(),mod_id:"survey".into(),label:"Survey".into(),
            ruleset:1,classes:[crate::world::class::PEON].into_iter().collect(),
        });
        assert!(!mission.kingdoms.iter().any(|k|k.civilization==17));
        assert!(!mission.objects.iter().any(|o|o.civilization==17));
        let header=Container::from_bytes(raw.clone()).unwrap().get("MAPS/opentzar.header").unwrap();
        let trigger=Trigger{when:TriggerWhen::After(5),action:TriggerAction::Spawn{
            class:crate::world::class::PEON as u16,count:5,owner:1,nation:17,rect:[10,10,20,20],
        }};
        let members=triggers::append(&header,&[],&[],&[],&trigger).unwrap();
        mission.script=Script::parse(script::counts(&members.header),&members.events,&members.actions,&members.rules).unwrap();
        assert!(matches!(&mission.script.actions[1].value,Action::Spawn{civilization:17,..}));
        let container=Container::from_bytes(raw.clone()).unwrap();
        let manifest=Requirements::read(&container,&registry).unwrap().with_objects(&mission,&registry).unwrap();
        let decoded:Requirements=serde_json::from_slice(&manifest).unwrap();
        assert_eq!(decoded.nations.get(&17).map(String::as_str),Some("survey:nation"));
        assert_eq!(decoded.required_mods.get("survey"),Some(&2));
        let saved=Container::from_bytes(set_root_member(&raw,MEMBER,manifest).unwrap()).unwrap();
        assert!(Requirements::read(&saved,&registry).is_ok());
        assert!(Requirements::read(&saved,&Registry::default()).err().unwrap().to_string().contains("survey"));
        registry.epochs.insert("survey".into(),3);
        assert!(Requirements::read(&saved,&registry).err().unwrap().to_string().contains("Niezgodny mod"));
        registry.epochs.insert("survey".into(),2);
        registry.nations.get_mut(&17).unwrap().key="survey:other".into();
        assert!(Requirements::read(&saved,&registry).err().unwrap().to_string().contains("17"));
    }

    #[test]
    fn editor_wmp_compat_manifest() {
        let source = fixture(&[(b"map.events", b"event"), (b"unknown", &[0,255,37])]);
        let mut registry = Registry::default();
        let container = |bytes| Container::from_bytes(bytes).unwrap();
        assert!(Requirements::read(&container(source.clone()), &registry).is_ok());
        let dependency = br#"{"format":1,"required_mods":{"survey":2}}"#.to_vec();
        let copy = set_root_member(&source, MEMBER, dependency).unwrap();
        assert_eq!(read(&copy).unwrap().files[b"unknown".as_slice()].data, [0,255,37]);
        assert_eq!(read(&copy).unwrap().files[b"map.events".as_slice()].data, b"event");
        assert_eq!(read(&source).unwrap().files.len(), 2);
        let error = |bytes: Vec<u8>, registry: &Registry| Requirements::read(&container(bytes),registry)
            .err().unwrap().to_string();
        assert!(error(copy.clone(), &registry).contains("Brak moda"));
        registry.epochs.insert("survey".into(), 1);
        assert!(error(copy.clone(), &registry).contains("Niezgodny mod"));
        registry.epochs.insert("survey".into(), 2);
        assert!(Requirements::read(&container(copy.clone()), &registry).is_ok());
        let future = set_root_member(&copy, MEMBER, br#"{"format":2,"required_mods":{}}"#.to_vec()).unwrap();
        assert!(error(future, &registry).contains("wersja"));
    }
}

#[cfg(test)]
mod reference {
    use super::*;
    use crate::world::{class, editor_catalog::{hpfs, workspace::Workspace}};
    use std::fs;
    #[test]
    fn editor_reference_scenario_roundtrip() {
        let input = include_bytes!("editor_catalog/fixtures/legacy-scenario-v0.wmp").to_vec();
        let workspace = Workspace::open(input.clone()).unwrap();
        let mission = &workspace.state.mission;
        assert_eq!((mission.script.events.len(),mission.script.actions.len(),mission.script.rules.len()),(1,1,1));
        let worker = mission.objects.iter().find(|o|o.class==class::PEON).unwrap();
        assert_eq!((worker.health,worker.max_health,worker.word(22),worker.word(24),worker.byte(26)),(13,71,35,6,9));
        let dir = std::env::temp_dir().join(format!("ot-compat-{}",std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path=dir.join("scenario.wmp");
        workspace.save_as(&path).unwrap();
        let saved=fs::read(&path).unwrap();
        let after=hpfs::read(&saved).unwrap();
        for (name,entry) in hpfs::read(&input).unwrap().files {
            assert_eq!(after.files[&name].data,entry.data);
        }
        let reopened=Workspace::open(saved.clone()).unwrap();
        assert_eq!(reopened.state.mission.objects.len(), mission.objects.len());
        let campaign=Container::from_bytes(hpfs::fixture(&[(b"chapter.wmp",&saved)])).unwrap();
        let chapter=campaign.open_nested("chapter.wmp").unwrap();
        let grid=crate::map::MapGrid::read(&chapter,"MAPS/opentzar.header").unwrap();
        let nested=MissionWorld::read_original(&chapter,&grid).unwrap();
        assert_eq!(nested.script.rules.len(),1);
        assert_eq!(nested.objects.len(),mission.objects.len());
        fs::remove_dir_all(dir).unwrap();
    }
}
