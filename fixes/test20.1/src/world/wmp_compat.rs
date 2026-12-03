//! Embedded at the WMP root. Absence means the original, unversioned layout.
use crate::{Result, hpfs::Container};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use super::{MapObject, mod_objects::Registry};

pub const MEMBER: &str = "opentzar.compat.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    format: u32,
    // Data epochs change only when existing content becomes incompatible.
    required_mods: BTreeMap<String, u32>,
}
impl Requirements {
    pub fn read(container: &Container, registry: &Registry) -> Result<Self> {
        let mut entries = container.entries.iter().filter(|e| e.name.eq_ignore_ascii_case(MEMBER));
        let Some(entry) = entries.next() else {
            return Ok(Self { format: 1, required_mods: BTreeMap::new() });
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
        Ok(manifest)
    }
    pub fn with_objects(mut self, objects: &[MapObject], registry: &Registry) -> Result<Vec<u8>> {
        for object in objects {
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
