//! Scan addon directories and build AddonInfo entries from TOC files.

use super::state::AddonInfo;
use crate::toc::TocCache;
use sim_system::lua_api::addon_scan::addon_info_from_toc;

/// Scan an addons directory and return AddonInfo for each valid addon folder.
pub(crate) fn scan_addon_entries(tocs: &TocCache, addons_path: &std::path::Path) -> Vec<AddonInfo> {
    let Ok(entries) = std::fs::read_dir(addons_path) else {
        return Vec::new();
    };
    let mut addons = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if name.starts_with('.') || name == "BlizzardUI" {
            continue;
        }
        let Some(toc_path) = crate::loader::find_toc_file(&path) else {
            continue;
        };
        let toc = tocs.get(&toc_path).ok();
        addons.push(addon_info_from_toc(&name, toc.as_deref()));
    }
    addons
}
