use std::{path::Path, sync::OnceLock};

static ENABLED: OnceLock<bool> = OnceLock::new();

pub(super) fn configure(root: &Path) {
    let _ = ENABLED.set(override_switch().unwrap_or_else(|| {
        std::fs::read_to_string(root.join("Mods").join("Pathfinding").join("enabled.txt"))
            .ok().is_some_and(|s| s.trim() == "1")
    }));
}

fn override_switch() -> Option<bool> {
    match std::env::var("OT_PF_MOD").ok().as_deref() {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

pub(super) fn enabled() -> bool {
    *ENABLED.get_or_init(|| override_switch().unwrap_or(false))
}
