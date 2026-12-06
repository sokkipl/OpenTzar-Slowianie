//! Shared class metadata for the native editor. This is the engine's class
//! table, not a list of active nation-specific assets or placeable templates.
use super::{class, CLASSES, MapObject, ObjectLibrary};
pub mod records;
pub mod hpfs;
pub mod draft;
pub mod save;
pub mod session;
pub mod scene;
pub mod templates;
pub mod paint;
pub mod workspace;
pub mod newmap;
pub mod triggers;
pub mod campaign;
pub mod technology;
pub mod ai_settings;
pub mod hero;
pub mod conversations;
pub mod inventory;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassKind {
    Reserved,
    Marker,
    Unit,
    Building,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClassEntry {
    pub id: usize,
    pub key: &'static str,
    pub stored_base: usize,
    pub kind: ClassKind,
}

/// IDs are the exact indices of the live engine class table. Preserve reserved
/// slots so that no subsequent IDs shift. Availability must be resolved from
/// the active game assets before offering a class in the editor palette.
pub fn class_catalog() -> Vec<ClassEntry> {
    CLASSES
        .iter()
        .enumerate()
        .map(|(id, &key)| {
            let kind = if id == class::NONE || key.starts_with("not used") {
                ClassKind::Reserved
            } else if class::is_marker(id) {
                ClassKind::Marker
            } else if class::is_unit(id) {
                ClassKind::Unit
            } else if (class::TOWER_STONE..=class::EVILCASTLE).contains(&id) || id == class::DUMMY {
                ClassKind::Building
            } else {
                ClassKind::Other
            };
            ClassEntry { id, key, stored_base: class::stored_base(id), kind }
        })
        .collect()
}

/// Currently selectable nations, following the same switch as the game.
/// This engine version still has a fixed civilization implementation; this
/// function does not register arbitrary new nations by itself.
pub fn selectable_nations() -> Vec<u8> {
    (1..=super::max_selectable_civilization()).chain(super::mod_objects::active().nations.keys().copied()).collect()
}

/// Build an in-memory preview using the engine's object constructor. The
/// caller must supply a class already approved by its active nation catalog.
/// The result is a runtime object for the existing renderer, NOT a WMP
/// template: runtime data is not proven to be a complete native record.
pub fn preview_object(
    lib: &ObjectLibrary,
    class_id: usize,
    nation: u8,
    allowed: impl Fn(u8, usize) -> bool,
) -> crate::Result<MapObject> {
    let key = CLASSES.get(class_id).ok_or_else(|| crate::invalid("Unknown editor class"))?;
    if !selectable_nations().contains(&nation) ||
        !allowed(nation, class_id) ||
        !lib.objects.contains_key(*key) ||
        !(class::is_unit(class_id) ||
          (class::TOWER_STONE..=class::EVILCASTLE).contains(&class_id) ||
          class_id == class::DUMMY) {
        return Err(crate::invalid("Class is not available for editor preview"));
    }
    let mut ids = Default::default();
    let object = super::starting::new_object(&mut ids, 1, class_id, 1, nation, [0, 0], lib)?;
    Ok(object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_catalog_preserves_engine_ids() {
        let catalog = class_catalog();
        let frozen: Vec<_> = include_str!("editor_catalog/class-ids-v1.txt").lines().collect();
        assert_eq!(CLASSES.get(..frozen.len()), Some(frozen.as_slice()), "Historic WMP class IDs changed");
        assert_eq!(catalog.len(), CLASSES.len());
        for (i, entry) in catalog.iter().enumerate() {
            assert_eq!(entry.id, i);
            assert_eq!(entry.key, CLASSES[i]);
            assert_eq!(entry.stored_base, class::stored_base(i));
        }
        for (id, historic) in include_str!("editor_catalog/spell-ids-v1.txt").lines().enumerate() {
            assert_eq!(super::super::spell_key(id as u8), Some(historic));
        }
        assert_eq!(catalog[86].kind, ClassKind::Reserved);
        assert_eq!(catalog[88].kind, ClassKind::Reserved);
        assert_eq!(catalog[class::LESZY].key, "leszy");
        assert_eq!(catalog[class::TRIBAL].key, "tribal");
        assert_eq!(catalog[class::WATCHER].key, "watcher");
        assert_eq!(catalog[class::GATE_STONE].stored_base, class::GATE_WOOD);
        assert_eq!(catalog[class::GROUND_OBJECT].stored_base, class::ANIMATION);
        assert_eq!(catalog[class::LESZY].kind, ClassKind::Unit);
        assert_eq!(catalog[class::CASTLE].kind, ClassKind::Building);
        assert_eq!(catalog[class::DUMMY].kind, ClassKind::Building);
    }
}
