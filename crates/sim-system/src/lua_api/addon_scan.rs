//! Scan addon directories and build AddonInfo entries from TOC files.

use super::state::AddonInfo;
use crate::toc::TocFile;

pub fn addon_info_from_toc(name: &str, toc: Option<&TocFile>) -> AddonInfo {
    let Some(t) = toc else {
        return AddonInfo {
            folder_name: name.to_string(),
            title: name.to_string(),
            enabled: true,
            ..Default::default()
        };
    };
    let title = t
        .metadata
        .get("Title")
        .cloned()
        .unwrap_or_else(|| name.to_string());
    let notes = t.metadata.get("Notes").cloned().unwrap_or_default();
    let load_on_demand = t
        .metadata
        .get("LoadOnDemand")
        .map(|v| v == "1")
        .unwrap_or(false);
    AddonInfo {
        folder_name: name.to_string(),
        addon_dir: Some(t.addon_dir.clone()),
        title,
        notes,
        enabled: true,
        load_on_demand,
        use_secure_env: t.is_secure_env(),
        dependencies: t.dependencies(),
        metadata: t.metadata.clone(),
        default_enabled: t.default_enabled(),
        ..Default::default()
    }
}
