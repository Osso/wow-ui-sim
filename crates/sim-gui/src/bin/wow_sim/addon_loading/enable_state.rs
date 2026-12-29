use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use wow_ui_sim::addon_enable_state::{local_addons_txt_path, read_addon_enable_overrides};
use wow_ui_sim::saved_variables::SavedVariablesManager;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::{TocCache, TocFile};

pub(super) fn addon_enabled(
    name: &str,
    metadata: &super::AddonMetadata,
    enable_overrides: Option<&HashMap<String, bool>>,
) -> bool {
    match enable_overrides {
        Some(overrides) => overrides
            .get(name)
            .copied()
            .unwrap_or(metadata.default_enabled),
        None => metadata.default_enabled,
    }
}

pub(super) fn addon_enable_overrides(
    saved_vars: Option<&SavedVariablesManager>,
    session_wtf_path: &Path,
) -> Option<HashMap<String, bool>> {
    let mut overrides = character_addon_enable_overrides(saved_vars).unwrap_or_default();

    if let Ok(local_overrides) =
        read_addon_enable_overrides(&local_addons_txt_path(session_wtf_path))
    {
        overrides.extend(local_overrides);
    }

    (!overrides.is_empty()).then_some(overrides)
}

fn character_addon_enable_overrides(
    saved_vars: Option<&SavedVariablesManager>,
) -> Option<HashMap<String, bool>> {
    let config = saved_vars
        .and_then(SavedVariablesManager::wtf_config)
        .cloned()
        .or_else(wow_ui_sim::paths::default_wtf_config)?;
    let path = config
        .wtf_path
        .join("Account")
        .join(&config.account)
        .join(&config.realm)
        .join(&config.character)
        .join("AddOns.txt");
    read_addon_enable_overrides(&path).ok()
}

/// VERIFIED: a disabled required dependency stops its parent (`DEP_DISABLED`), and so does each
/// failed required dependency. INFERRED: the same in a dependency cycle. The blocked add-ons are
/// found first and stay disabled, so both loops only add entries and end.
pub(super) fn dependency_aware_enable_overrides(
    tocs: &TocCache,
    addons: &[(String, PathBuf)],
    enable_overrides: Option<&HashMap<String, bool>>,
    screen: ScreenKind,
) -> Option<HashMap<String, bool>> {
    let mut effective = enable_overrides?.clone();
    let addon_tocs = addon_toc_map(tocs, addons);
    extend_until_stable(&mut effective, false, |effective| {
        collect_blocked_addons(&addon_tocs, effective, screen)
    });
    extend_until_stable(&mut effective, true, |effective| {
        collect_new_dependency_enables(&addon_tocs, effective, screen)
    });
    Some(effective)
}

fn extend_until_stable(
    effective: &mut HashMap<String, bool>,
    enabled: bool,
    collect: impl Fn(&HashMap<String, bool>) -> Vec<String>,
) {
    loop {
        let names = collect(effective);
        if names.is_empty() {
            return;
        }
        effective.extend(names.into_iter().map(|name| (name, enabled)));
    }
}

fn addon_toc_map(tocs: &TocCache, addons: &[(String, PathBuf)]) -> HashMap<String, Rc<TocFile>> {
    addons
        .iter()
        .filter_map(|(name, path)| tocs.get(path).ok().map(|toc| (name.clone(), toc)))
        .collect()
}

/// Dependencies of enabled add-ons that have no entry yet.
fn collect_new_dependency_enables(
    addon_tocs: &HashMap<String, Rc<TocFile>>,
    effective: &HashMap<String, bool>,
    screen: ScreenKind,
) -> Vec<String> {
    addon_tocs
        .iter()
        .filter(|(name, toc)| effective_addon_enabled(name, toc, effective))
        .flat_map(|(_, toc)| toc.dependencies_for_screen(screen))
        .filter(|dependency| {
            addon_tocs.contains_key(dependency) && !effective.contains_key(dependency)
        })
        .collect()
}

/// Add-ons that are not disabled yet and require a disabled one.
fn collect_blocked_addons(
    addon_tocs: &HashMap<String, Rc<TocFile>>,
    effective: &HashMap<String, bool>,
    screen: ScreenKind,
) -> Vec<String> {
    let disabled = |name: &String| effective.get(name) == Some(&false);
    addon_tocs
        .iter()
        .filter(|(name, toc)| {
            !disabled(name) && toc.dependencies_for_screen(screen).iter().any(disabled)
        })
        .map(|(name, _)| name.clone())
        .collect()
}

fn effective_addon_enabled(name: &str, toc: &TocFile, effective: &HashMap<String, bool>) -> bool {
    effective
        .get(name)
        .copied()
        .unwrap_or(toc.default_enabled())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // Keep the established read-only import override out of parallel tests.
    fn is_isolated_import_process(test_name: &str) -> bool {
        const CHILD_TEST: &str = "WOW_SIM_ENABLE_STATE_CHILD_TEST";
        if std::env::var(CHILD_TEST).as_deref() == Ok(test_name) {
            return true;
        }
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("addon_loading::enable_state::tests::{test_name}"),
                "--nocapture",
            ])
            .env(CHILD_TEST, test_name)
            .env_remove("WOW_SIM_ADDONS_TXT")
            .output()
            .expect("run isolated enable-state test");
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        false
    }

    struct ScopedWtfEnv {
        previous_wtf_path: Option<std::ffi::OsString>,
        previous_account: Option<std::ffi::OsString>,
        previous_realm: Option<std::ffi::OsString>,
        previous_character: Option<std::ffi::OsString>,
    }

    impl ScopedWtfEnv {
        fn set(path: &Path, account: &str, realm: &str, character: &str) -> Self {
            let previous_wtf_path = std::env::var_os("WOW_SIM_WTF_PATH");
            let previous_account = std::env::var_os("WOW_SIM_WTF_ACCOUNT");
            let previous_realm = std::env::var_os("WOW_SIM_WTF_REALM");
            let previous_character = std::env::var_os("WOW_SIM_WTF_CHARACTER");
            unsafe {
                std::env::set_var("WOW_SIM_WTF_PATH", path);
                std::env::set_var("WOW_SIM_WTF_ACCOUNT", account);
                std::env::set_var("WOW_SIM_WTF_REALM", realm);
                std::env::set_var("WOW_SIM_WTF_CHARACTER", character);
            }
            Self {
                previous_wtf_path,
                previous_account,
                previous_realm,
                previous_character,
            }
        }
    }

    impl Drop for ScopedWtfEnv {
        fn drop(&mut self) {
            restore_env_var("WOW_SIM_WTF_PATH", &self.previous_wtf_path);
            restore_env_var("WOW_SIM_WTF_ACCOUNT", &self.previous_account);
            restore_env_var("WOW_SIM_WTF_REALM", &self.previous_realm);
            restore_env_var("WOW_SIM_WTF_CHARACTER", &self.previous_character);
        }
    }

    fn restore_env_var(name: &str, previous: &Option<std::ffi::OsString>) {
        unsafe {
            match previous {
                Some(previous) => std::env::set_var(name, previous),
                None => std::env::remove_var(name),
            }
        }
    }

    fn metadata(default_enabled: bool) -> super::super::AddonMetadata {
        super::super::AddonMetadata {
            addon_dir: None,
            title: "TestAddon".to_string(),
            notes: String::new(),
            metadata: wow_ui_sim::toc::TocMetadata::default(),
            load_with: Vec::new(),
            load_on_demand: false,
            default_enabled,
            dependencies: Vec::new(),
            use_secure_env: false,
        }
    }

    fn write_addon_toc(root: &Path, name: &str, toc: &str) -> (String, PathBuf) {
        let addon_dir = root.join(name);
        std::fs::create_dir_all(&addon_dir).expect("create addon dir");
        let toc_path = addon_dir.join(format!("{name}.toc"));
        std::fs::write(&toc_path, toc).expect("write toc");
        (name.to_string(), toc_path)
    }

    #[test]
    fn addon_enabled_uses_character_addons_txt_before_toc_default() {
        let metadata = metadata(true);
        let overrides = HashMap::from([("DisabledByCharacter".to_string(), false)]);

        assert!(!addon_enabled(
            "DisabledByCharacter",
            &metadata,
            Some(&overrides)
        ));
        assert!(addon_enabled(
            "MissingFromAddOnsTxt",
            &metadata,
            Some(&overrides)
        ));
    }

    #[test]
    fn addon_enabled_preserves_disabled_toc_default_when_missing_from_addons_txt() {
        let metadata = metadata(false);
        let overrides = HashMap::new();

        assert!(!addon_enabled(
            "DefaultDisabledAddon",
            &metadata,
            Some(&overrides)
        ));
    }

    #[test]
    fn addon_enable_overrides_reads_character_addons_txt() {
        if !is_isolated_import_process("addon_enable_overrides_reads_character_addons_txt") {
            return;
        }
        let temp = tempfile::tempdir().expect("tempdir");
        let session = temp.path().join("session");
        let addon_state_dir = temp.path().join("Account/Test/Test Realm/Testhero");
        std::fs::create_dir_all(&addon_state_dir).expect("create character dir");
        std::fs::write(
            addon_state_dir.join("AddOns.txt"),
            "EnabledAddon: enabled\nDisabledAddon: disabled\n",
        )
        .expect("write AddOns.txt");

        let mut saved_vars =
            SavedVariablesManager::with_storage_dir(session.join("SavedVariables"));
        saved_vars.set_wtf_config(wow_ui_sim::saved_variables::WtfConfig::new(
            temp.path(),
            "Test",
            "Test Realm",
            "Testhero",
        ));

        let overrides =
            addon_enable_overrides(Some(&saved_vars), &session).expect("read overrides");

        assert_eq!(overrides.get("EnabledAddon"), Some(&true));
        assert_eq!(overrides.get("DisabledAddon"), Some(&false));
    }

    #[test]
    fn addon_enable_overrides_reads_character_addons_txt_without_saved_variables_manager() {
        if !is_isolated_import_process(
            "addon_enable_overrides_reads_character_addons_txt_without_saved_variables_manager",
        ) {
            return;
        }
        let temp = tempfile::tempdir().expect("tempdir");

        let wtf_dir = temp.path().join("wtf");
        let session = temp.path().join("session");
        let addon_state_dir = wtf_dir.join("Account/Test/Test Realm/Testhero");
        std::fs::create_dir_all(&addon_state_dir).expect("create character dir");
        std::fs::write(
            addon_state_dir.join("AddOns.txt"),
            "EnabledAddon: enabled\nEllesmereUIActionBars: disabled\n",
        )
        .expect("write WTF AddOns.txt");
        let _wtf_env = ScopedWtfEnv::set(&wtf_dir, "Test", "Test Realm", "Testhero");

        let overrides = addon_enable_overrides(None, &session).expect("read overrides");

        assert_eq!(overrides.get("EnabledAddon"), Some(&true));
        assert_eq!(overrides.get("EllesmereUIActionBars"), Some(&false));
    }

    #[test]
    fn addon_enable_overrides_merges_local_over_character_addons_txt() {
        if !is_isolated_import_process(
            "addon_enable_overrides_merges_local_over_character_addons_txt",
        ) {
            return;
        }
        let temp = tempfile::tempdir().expect("tempdir");
        let session = temp.path().join("session");
        std::fs::create_dir(&session).unwrap();
        let local_path = local_addons_txt_path(&session);
        std::fs::write(&local_path, "LocalDisabled: disabled\n").expect("write local AddOns.txt");

        let wtf_dir = temp.path().join("wtf");
        let addon_state_dir = wtf_dir.join("Account/Test/Test Realm/Testhero");
        std::fs::create_dir_all(&addon_state_dir).expect("create character dir");
        std::fs::write(
            addon_state_dir.join("AddOns.txt"),
            "LocalDisabled: enabled\nWtfDisabled: disabled\n",
        )
        .expect("write WTF AddOns.txt");
        let mut saved_vars =
            SavedVariablesManager::with_storage_dir(session.join("SavedVariables"));
        saved_vars.set_wtf_config(wow_ui_sim::saved_variables::WtfConfig::new(
            &wtf_dir,
            "Test",
            "Test Realm",
            "Testhero",
        ));

        let overrides =
            addon_enable_overrides(Some(&saved_vars), &session).expect("read overrides");

        assert_eq!(overrides.get("LocalDisabled"), Some(&false));
        assert_eq!(overrides.get("WtfDisabled"), Some(&false));
    }

    #[test]
    fn dependency_aware_overrides_enable_required_deps() {
        let temp = tempfile::tempdir().expect("tempdir");
        let addons = vec![
            write_addon_toc(
                temp.path(),
                "ParentAddon",
                "## Interface: 120005\n## Dependencies: RequiredAddon\n",
            ),
            write_addon_toc(temp.path(), "RequiredAddon", "## Interface: 120005\n"),
        ];
        let overrides = HashMap::from([("ParentAddon".to_string(), true)]);

        let effective = dependency_aware_enable_overrides(
            &TocCache::default(),
            &addons,
            Some(&overrides),
            ScreenKind::Game,
        )
        .expect("effective map");

        assert_eq!(effective.get("ParentAddon"), Some(&true));
        assert_eq!(effective.get("RequiredAddon"), Some(&true));
    }

    #[test]
    fn dependency_aware_overrides_do_not_enable_absent_optional_deps() {
        let temp = tempfile::tempdir().expect("tempdir");
        let addons = vec![
            write_addon_toc(
                temp.path(),
                "ParentAddon",
                "## Interface: 120005\n## OptionalDeps: OptionalAddon\n",
            ),
            write_addon_toc(temp.path(), "OptionalAddon", "## Interface: 120005\n"),
        ];
        let overrides = HashMap::from([("ParentAddon".to_string(), true)]);

        let effective = dependency_aware_enable_overrides(
            &TocCache::default(),
            &addons,
            Some(&overrides),
            ScreenKind::Game,
        )
        .expect("effective map");

        assert_eq!(effective.get("ParentAddon"), Some(&true));
        assert_eq!(effective.get("OptionalAddon"), None);
    }

    #[test]
    fn dependency_aware_overrides_respect_explicit_disabled_optional_deps() {
        let temp = tempfile::tempdir().expect("tempdir");
        let addons = vec![
            write_addon_toc(
                temp.path(),
                "ParentAddon",
                "## Interface: 120005\n## OptionalDeps: OptionalAddon\n",
            ),
            write_addon_toc(temp.path(), "OptionalAddon", "## Interface: 120005\n"),
        ];
        let overrides = HashMap::from([
            ("ParentAddon".to_string(), true),
            ("OptionalAddon".to_string(), false),
        ]);

        let effective = dependency_aware_enable_overrides(
            &TocCache::default(),
            &addons,
            Some(&overrides),
            ScreenKind::Game,
        )
        .expect("effective map");

        assert_eq!(effective.get("ParentAddon"), Some(&true));
        assert_eq!(effective.get("OptionalAddon"), Some(&false));
    }

    #[test]
    fn dependency_aware_overrides_disable_addons_with_disabled_required_deps() {
        let temp = tempfile::tempdir().expect("tempdir");
        let addons = vec![
            write_addon_toc(
                temp.path(),
                "PluginAddon",
                "## Interface: 120005\n## Dependencies: RequiredAddon\n",
            ),
            write_addon_toc(temp.path(), "RequiredAddon", "## Interface: 120005\n"),
        ];
        let overrides = HashMap::from([
            ("PluginAddon".to_string(), true),
            ("RequiredAddon".to_string(), false),
        ]);

        let effective = dependency_aware_enable_overrides(
            &TocCache::default(),
            &addons,
            Some(&overrides),
            ScreenKind::Game,
        )
        .expect("effective map");

        assert_eq!(effective.get("RequiredAddon"), Some(&false));
        assert_eq!(effective.get("PluginAddon"), Some(&false));
    }

    #[test]
    fn dependency_aware_overrides_disable_default_enabled_addons_with_disabled_required_deps() {
        let temp = tempfile::tempdir().expect("tempdir");
        let addons = vec![
            write_addon_toc(
                temp.path(),
                "PluginAddon",
                "## Interface: 120005\n## Dependencies: RequiredAddon\n",
            ),
            write_addon_toc(temp.path(), "RequiredAddon", "## Interface: 120005\n"),
        ];
        let overrides = HashMap::from([("RequiredAddon".to_string(), false)]);

        let effective = dependency_aware_enable_overrides(
            &TocCache::default(),
            &addons,
            Some(&overrides),
            ScreenKind::Game,
        )
        .expect("effective map");

        assert_eq!(effective.get("RequiredAddon"), Some(&false));
        assert_eq!(effective.get("PluginAddon"), Some(&false));
    }

    #[test]
    fn dependency_cycle_with_a_disabled_member_dependency_ends_with_the_cycle_disabled() {
        let temp = tempfile::tempdir().expect("tempdir");
        let addons = vec![
            write_addon_toc(
                temp.path(),
                "A",
                "## Interface: 120005\n## Dependencies: B\n",
            ),
            write_addon_toc(
                temp.path(),
                "B",
                "## Interface: 120005\n## Dependencies: A, C\n",
            ),
            write_addon_toc(temp.path(), "C", "## Interface: 120005\n"),
        ];
        let effective_with = |overrides: HashMap<String, bool>| {
            dependency_aware_enable_overrides(
                &TocCache::default(),
                &addons,
                Some(&overrides),
                ScreenKind::Game,
            )
            .expect("effective map")
        };

        let blocked = effective_with(HashMap::from([("C".to_string(), false)]));
        assert_eq!(["A", "B", "C"].map(|name| blocked[name]), [false; 3]);

        let allowed = effective_with(HashMap::from([("A".to_string(), true)]));
        assert_eq!(["A", "B", "C"].map(|name| allowed[name]), [true; 3]);
    }

    #[test]
    fn disabled_dependency_of_another_screen_does_not_block() {
        let temp = tempfile::tempdir().expect("tempdir");
        let toc = "## Interface: 120005\n## Dependencies: GlueLibrary [AllowLoad glue]\n";
        let addons = vec![write_addon_toc(temp.path(), "GameAddon", toc)];
        let overrides = HashMap::from([("GlueLibrary".to_string(), false)]);
        let tocs = TocCache::default();
        let enabled = |screen| {
            dependency_aware_enable_overrides(&tocs, &addons, Some(&overrides), screen)
                .expect("effective map")
                .get("GameAddon")
                .copied()
        };

        assert_eq!(enabled(ScreenKind::Game), None);
        assert_eq!(enabled(ScreenKind::CharacterSelect), Some(false));
    }
}
