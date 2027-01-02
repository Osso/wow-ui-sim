use std::path::PathBuf;

pub const RETAIL_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/retail.txt");
pub const PTR_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/ptr.txt");
pub const WRATH_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/wrath.txt");
const MISTS_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/mists.txt");
const ERA_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/era.txt");
const ANNIVERSARY_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/anniversary.txt");
const WOWFOREVER_BLIZZARD_UI_MANIFEST: &str =
    include_str!("../../../data/blizzard/blizzard-ui-files/wowforever.txt");

/// Root of the profile-scoped Blizzard UI cache, holding one subdirectory per profile.
pub fn default_cache_root_path() -> crate::Result<PathBuf> {
    dirs::cache_dir()
        .map(|dir| dir.join("wow-ui-sim/blizzard-ui"))
        .ok_or_else(|| crate::Error::Other("could not determine user cache directory".to_string()))
}

pub fn default_cache_addons_path() -> crate::Result<PathBuf> {
    default_cache_root_path().map(|root| {
        root.join(crate::client_profile::ACTIVE.cache_subdir())
            .join("AddOns")
    })
}

pub fn manifest_entries() -> impl Iterator<Item = &'static str> {
    active_blizzard_ui_manifest()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
}

/// Whether `folder_name` is a built-in Blizzard addon for the active profile.
///
/// The client treats every addon shipped in its interface data as built-in, whatever
/// the folder is called (retail ships `Deprecated_PaperDoll` and `middleclass`). The
/// committed manifest mirrors that data; the `Blizzard_` prefix covers built-in
/// folders outside it, such as synthetic fixture trees.
pub fn is_builtin_addon_folder(folder_name: &str) -> bool {
    static MANIFEST_FOLDERS: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    folder_name.starts_with("Blizzard_")
        || MANIFEST_FOLDERS
            .get_or_init(|| {
                manifest_entries()
                    .filter_map(|entry| entry.split_once('/').map(|(folder, _)| folder))
                    .collect()
            })
            .contains(folder_name)
}

pub fn active_blizzard_ui_manifest() -> &'static str {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => RETAIL_BLIZZARD_UI_MANIFEST,
        crate::client_profile::ClientProfile::Ptr => PTR_BLIZZARD_UI_MANIFEST,
        crate::client_profile::ClientProfile::Wrath => WRATH_BLIZZARD_UI_MANIFEST,
        crate::client_profile::ClientProfile::Mists => MISTS_BLIZZARD_UI_MANIFEST,
        crate::client_profile::ClientProfile::Era => ERA_BLIZZARD_UI_MANIFEST,
        crate::client_profile::ClientProfile::Anniversary => ANNIVERSARY_BLIZZARD_UI_MANIFEST,
        crate::client_profile::ClientProfile::WowForever => WOWFOREVER_BLIZZARD_UI_MANIFEST,
    }
}
