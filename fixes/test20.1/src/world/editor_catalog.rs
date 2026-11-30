//! Shared class metadata for the native editor. This is the engine's class
//! table, not a list of active nation-specific assets or placeable templates.
use super::{class, CLASSES};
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
            } else if (class::TOWER_STONE..=class::EVILCASTLE).contains(&id) {
                ClassKind::Building
            } else {
                ClassKind::Other
            };
            ClassEntry { id, key, stored_base: class::stored_base(id), kind }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_catalog_preserves_engine_ids() {
        let catalog = class_catalog();
        assert_eq!(catalog.len(), CLASSES.len());
        for (i, entry) in catalog.iter().enumerate() {
            assert_eq!(entry.id, i);
            assert_eq!(entry.key, CLASSES[i]);
            assert_eq!(entry.stored_base, class::stored_base(i));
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
    }
}
