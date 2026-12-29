use super::{
    is_addon_loaded, load_one_blizzard_addon, should_load_registered_addon,
    startup_bootstrap_eligible,
};
use std::collections::HashSet;
use std::path::PathBuf;
use wow_ui_sim::loader::{LoadTiming, discover_blizzard_addon_closure_with_tocs};
use wow_ui_sim::logging;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::SavedVariablesManager;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocCache;

pub(super) fn load_required_blizzard_dependencies_for_addons(
    env: &WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    screen: ScreenKind,
    addons: &[(String, PathBuf)],
) {
    let roots = required_blizzard_dependencies(env, screen, addons);
    if roots.is_empty() {
        return;
    }
    let tocs = env.toc_cache();

    let blizzard_ui_path = match wow_ui_sim::paths::default_blizzard_ui_addons_path() {
        Ok(path) => path,
        Err(error) => {
            mark_unresolved_blizzard_dependencies(env, &tocs, screen, addons, &error);
            return;
        }
    };
    let root_refs = roots.iter().map(String::as_str).collect::<Vec<_>>();
    let dependencies =
        discover_blizzard_addon_closure_with_tocs(&tocs, &blizzard_ui_path, screen, &root_refs);
    if dependencies.is_empty() {
        return;
    }
    load_blizzard_dependency_closure(env, saved_vars, dependencies);
}

fn mark_unresolved_blizzard_dependencies(
    env: &WowLuaEnv,
    tocs: &TocCache,
    screen: ScreenKind,
    addons: &[(String, PathBuf)],
    error: &impl std::fmt::Display,
) {
    for (name, toc_path) in addons {
        if should_load_registered_addon(env, name)
            && tocs.get(toc_path).is_ok_and(|toc| {
                !startup_bootstrap_eligible(&toc)
                    && toc
                        .dependencies_for_screen(screen)
                        .iter()
                        .any(|dependency| dependency.starts_with("Blizzard_"))
            })
        {
            env.mark_addon_initialization_failed(
                name,
                format!("Failed to resolve Blizzard addon dependencies: {error}"),
            );
        }
    }
    logging::println_elapsed(&format!(
        "Skipping Blizzard addon dependencies for third-party addons: {error}"
    ));
}

fn load_blizzard_dependency_closure(
    env: &WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    dependencies: Vec<(String, PathBuf)>,
) {
    logging::println_elapsed(&format!(
        "Loading {} Blizzard addon dependencies for third-party addons...",
        dependencies.len()
    ));
    let verbose = std::env::var("WOW_SIM_VERBOSE").is_ok();
    let mut timing = LoadTiming::default();
    for (name, toc_path) in dependencies {
        if is_addon_loaded(env, &name) {
            continue;
        }
        load_one_blizzard_addon(
            env,
            &name,
            &toc_path,
            super::StartupAddonLoadKind::Full,
            saved_vars,
            verbose,
            &mut timing,
        );
    }
}

/// Packaged dependencies of the add-ons that load in full. A bootstrap-only owner leaves its
/// dependencies on demand.
fn required_blizzard_dependencies(
    env: &WowLuaEnv,
    screen: ScreenKind,
    addons: &[(String, PathBuf)],
) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut dependencies = Vec::new();
    let tocs = env.toc_cache();
    for (name, toc_path) in addons {
        if !should_load_registered_addon(env, name) {
            continue;
        }
        let Ok(toc) = tocs.get(toc_path) else {
            continue;
        };
        if startup_bootstrap_eligible(&toc) {
            continue;
        }
        for dependency in toc.dependencies_for_screen(screen) {
            if dependency.starts_with("Blizzard_") && seen.insert(dependency.clone()) {
                dependencies.push(dependency);
            }
        }
    }
    dependencies
}

#[cfg(test)]
mod tests {
    use super::required_blizzard_dependencies;
    use std::path::{Path, PathBuf};
    use wow_ui_sim::lua_api::WowLuaEnv;
    use wow_ui_sim::screen::ScreenKind;

    fn write_addon_with_toc(root: &Path, name: &str, toc: &str) -> PathBuf {
        let addon_dir = root.join(name);
        std::fs::create_dir_all(&addon_dir).expect("create addon dir");
        let toc_path = addon_dir.join(format!("{name}.toc"));
        std::fs::write(&toc_path, toc).expect("write toc");
        std::fs::write(addon_dir.join("main.lua"), "").expect("write lua");
        toc_path
    }

    #[test]
    fn required_blizzard_dependencies_reads_hard_toc_dependencies() {
        let temp = tempfile::tempdir().expect("tempdir");
        let toc_path = write_addon_with_toc(
            temp.path(),
            "CraftSim",
            "## Interface: 120005\n## Dependencies: Blizzard_Professions, Ace3\nmain.lua\n",
        );

        let disabled_toc = write_addon_with_toc(
            temp.path(),
            "DisabledCraftSim",
            "## Interface: 120005\n## Dependencies: Blizzard_MissingDependency\nmain.lua\n",
        );
        let addons = vec![
            ("CraftSim".to_string(), toc_path),
            ("DisabledCraftSim".to_string(), disabled_toc),
        ];
        let env = WowLuaEnv::new().unwrap();
        let overrides = std::collections::HashMap::from([("DisabledCraftSim".to_string(), false)]);
        super::super::register_discovered_addons(&env, &addons, Some(&overrides));
        let deps = required_blizzard_dependencies(&env, ScreenKind::Game, &addons);

        assert_eq!(deps, vec!["Blizzard_Professions"]);
    }

    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    #[test]
    fn bootstrap_only_owner_leaves_its_blizzard_dependency_on_demand() {
        let temp = tempfile::tempdir().expect("tempdir");
        let toc = |lines: &str| {
            format!("## Interface: 120005\n## Dependencies: Blizzard_Professions\n{lines}")
        };
        let lazy = toc("## LoadOnDemand: 1\nmain.lua [Bootstrap]\n");
        let lazy = write_addon_with_toc(temp.path(), "LazyOwner", &lazy);
        let eager = write_addon_with_toc(temp.path(), "EagerOwner", &toc("main.lua\n"));
        let mut addons = vec![("LazyOwner".to_string(), lazy)];
        let env = WowLuaEnv::new().unwrap();
        super::super::register_discovered_addons(&env, &addons, None);
        let deps = required_blizzard_dependencies(&env, ScreenKind::Game, &addons);
        assert!(deps.is_empty(), "{deps:?}");

        addons.push(("EagerOwner".to_string(), eager));
        super::super::register_discovered_addons(&env, &addons, None);
        let deps = required_blizzard_dependencies(&env, ScreenKind::Game, &addons);
        assert_eq!(deps, vec!["Blizzard_Professions"]);
    }
}
