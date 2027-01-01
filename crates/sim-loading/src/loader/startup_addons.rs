use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupAddonLoadKind {
    Full,
    BootstrapOnly,
}

pub struct StartupAddon {
    pub name: String,
    pub toc_path: PathBuf,
    pub kind: StartupAddonLoadKind,
}

pub fn uses_verified_load_with_semantics() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

/// Whether a startup addon gets its `ADDON_LOADED` before its `LoadWith` followers load.
/// VERIFIED on Retail 12.1.5 and Mists 5.5.4; UNKNOWN on Era, Anniversary and Wrath.
pub fn fires_addon_loaded_before_followers() -> bool {
    uses_verified_load_with_semantics()
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Mists
}

/// Whether runtime loading resolves registered TOC child declarations.
/// PTR inclusion is inferred because parser-to-resolver linkage remains unknown.
pub fn resolves_load_with_children() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    )
}

pub fn startup_bootstrap_eligible(toc: &TocFile) -> bool {
    cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    )) && toc.is_load_on_demand()
        && toc.has_bootstrap_files()
}

pub fn read_load_with_toc(tocs: &TocCache, toc_path: &Path) -> Option<std::rc::Rc<TocFile>> {
    tocs.get(toc_path)
        .inspect_err(|error| {
            tracing::warn!(
                "Cannot read addon TOC {} for LoadWith registration: {error}",
                toc_path.display()
            );
        })
        .ok()
}

/// Keep bootstrap-only addons in the ordinary dependency-ordered startup stream.
pub fn discover_blizzard_startup_addons_for_screen(
    directory: &Path,
    screen: ScreenKind,
) -> Vec<StartupAddon> {
    discover_blizzard_startup_addons_with_tocs(&TocCache::default(), directory, screen)
}

/// [`discover_blizzard_startup_addons_for_screen`], reading each TOC through the session cache.
pub fn discover_blizzard_startup_addons_with_tocs(
    tocs: &TocCache,
    directory: &Path,
    screen: ScreenKind,
) -> Vec<StartupAddon> {
    let Some((mut addons, mut pool)) =
        discover_blizzard_addon_toc_pools_for_screen(tocs, directory, screen)
    else {
        return Vec::new();
    };
    let dependencies = implicit_blizzard_startup_dependencies();
    pull_startup_prerequisites(&mut addons, &mut pool, &dependencies, screen);
    let bootstrap_names = insert_bootstrap_nodes(&mut addons, &mut pool, screen);
    let ordered =
        topological_sort_addons_with_extra_dependencies_for_screen(addons, &dependencies, screen);
    ordered
        .into_iter()
        .map(|(name, toc_path)| ordered_startup_addon(name, toc_path, &bootstrap_names))
        .collect()
}

fn ordered_startup_addon(
    name: String,
    toc_path: PathBuf,
    bootstrap_names: &HashSet<String>,
) -> StartupAddon {
    let kind = if bootstrap_names.contains(&name) {
        StartupAddonLoadKind::BootstrapOnly
    } else {
        StartupAddonLoadKind::Full
    };
    StartupAddon {
        name,
        toc_path,
        kind,
    }
}

fn insert_bootstrap_nodes(
    addons: &mut HashMap<String, TocEntry>,
    pool: &mut HashMap<String, TocEntry>,
    screen: ScreenKind,
) -> HashSet<String> {
    let bootstrap_names: HashSet<String> = pool
        .iter()
        .filter(|(name, (_, toc))| is_eligible_bootstrap_root(name, toc, screen))
        .map(|(name, _)| name.clone())
        .collect();
    for name in &bootstrap_names {
        if let Some(entry) = pool.remove(name) {
            addons.insert(name.clone(), entry);
        }
    }
    bootstrap_names
}

fn is_eligible_bootstrap_root(name: &str, toc: &TocFile, screen: ScreenKind) -> bool {
    if !is_builtin_addon_folder(name) || is_addon_excluded_for_active_profile(name) {
        return false;
    }
    if excluded_addons_for_screen(screen).contains(&name) {
        return false;
    }
    startup_bootstrap_eligible(toc)
}
