//! Default filesystem discovery for local WoW resources.

#[cfg(any(
    all(feature = "client-mists", test),
    all(feature = "client-ptr", test),
    all(feature = "client-wowforever", test)
))]
use sim_base::paths::addon_paths_for_install_root;
use sim_base::paths::addons_path_candidates;
#[cfg(all(feature = "client-wowforever", test))]
pub use sim_base::paths::blizzard_interface_art_root_for_install_root;
#[cfg(test)]
use sim_base::paths::bundled_addons_path_candidates_for_exe;
pub use sim_base::paths::default_addons_paths;
pub use sim_base::paths::default_session_wtf_path;
use sim_base::paths::env_path;
use sim_base::paths::existing_unique_paths;
use sim_base::paths::first_existing_path;
use sim_base::paths::install_roots_for_candidates;
#[cfg(test)]
use sim_base::paths::is_cargo_test_executable_path;
use sim_base::paths::push_env_path;
use sim_base::paths::wow_install_roots;
use std::path::{Path, PathBuf};

use crate::saved_variables::WtfConfig;

const ENV_WTF_PATH: &str = "WOW_SIM_WTF_PATH";
const ENV_WTF_ACCOUNT: &str = "WOW_SIM_WTF_ACCOUNT";
const ENV_WTF_REALM: &str = "WOW_SIM_WTF_REALM";
const ENV_WTF_CHARACTER: &str = "WOW_SIM_WTF_CHARACTER";

#[derive(Debug, Clone)]
pub struct WowResourcePaths {
    pub install_root: Option<PathBuf>,
    pub casc_data_path: Option<PathBuf>,
    pub interface_path: PathBuf,
    pub addons_path: PathBuf,
    pub wtf_path: Option<PathBuf>,
}

pub fn discover_wow_resources() -> WowResourcePaths {
    let install_root = first_existing_path(wow_install_roots());
    WowResourcePaths {
        casc_data_path: default_casc_data_path_for_root(install_root.as_ref()),
        interface_path: default_interface_path_for_root(install_root.as_ref()),
        addons_path: default_addons_path_for_root(install_root.as_ref()),
        wtf_path: default_wtf_path_for_root(install_root.as_ref()),
        install_root,
    }
}

pub fn default_textures_path() -> PathBuf {
    if let Some(path) = env_path("WOW_SIM_TEXTURES_PATH") {
        return path;
    }
    PathBuf::from("./textures")
}

pub fn default_casc_data_path() -> Option<PathBuf> {
    discover_wow_resources().casc_data_path
}

pub fn default_interface_path() -> PathBuf {
    discover_wow_resources().interface_path
}

/// Find third-party roots, replacing default discovery when CLI roots are supplied.
pub fn find_addons_paths(exclusive_paths: &[PathBuf]) -> Vec<PathBuf> {
    if exclusive_paths.is_empty() {
        return default_addons_paths();
    }
    existing_unique_paths(exclusive_paths.to_vec())
}

/// The WTF character that the environment and the folder order select. Contract:
/// docs/specs/character-identity.md.
pub fn default_wtf_config() -> Option<WtfConfig> {
    let wtf_path = discover_wow_resources().wtf_path?;
    let selected = [ENV_WTF_ACCOUNT, ENV_WTF_REALM, ENV_WTF_CHARACTER].map(env_string);
    let [account, realm, character] = preferred_wtf_identity(
        wtf_identities(&wtf_path),
        selected.each_ref().map(Option::as_deref),
    )?;
    Some(WtfConfig::new(wtf_path, &account, &realm, &character))
}

/// Which rule selected each part of the identity. It holds no name, so it can go to a log.
pub fn wtf_identity_rule(config: &WtfConfig) -> String {
    [
        ("account", ENV_WTF_ACCOUNT, &config.account),
        ("realm", ENV_WTF_REALM, &config.realm),
        ("character", ENV_WTF_CHARACTER, &config.character),
    ]
    .map(|(part, variable, name)| {
        let by_variable = env_string(variable).is_some_and(|value| same_folder_name(&value, name));
        format!(
            "{part} by {}",
            if by_variable { variable } else { "name order" }
        )
    })
    .join(", ")
}

/// Keep optional discovery, but require an explicitly selected character to exist.
pub fn try_default_wtf_config() -> crate::Result<Option<WtfConfig>> {
    let explicit_root = env_path(ENV_WTF_PATH);
    if let Some(root) = &explicit_root {
        require_wtf_directory(root, "root")?;
    }
    let Some(character) = env_string(ENV_WTF_CHARACTER) else {
        return Ok(default_wtf_config());
    };
    let wtf_path = explicit_root.or_else(default_wtf_path).ok_or_else(|| {
        crate::Error::Other(format!(
            "cannot select WTF character {character:?}: no WTF directory found"
        ))
    })?;
    explicit_wtf_config(
        wtf_path,
        env_string(ENV_WTF_ACCOUNT).as_deref(),
        env_string(ENV_WTF_REALM).as_deref(),
        &character,
    )
    .map(Some)
}

fn explicit_wtf_config(
    wtf_path: PathBuf,
    account: Option<&str>,
    realm: Option<&str>,
    character: &str,
) -> crate::Result<WtfConfig> {
    require_wtf_directory(&wtf_path, "root")?;
    let account_root = wtf_path.join("Account");
    if let Some(account) = account {
        let account_path = account_root.join(account);
        require_wtf_directory(&account_path, "account")?;
        if let Some(realm) = realm {
            let realm_path = account_path.join(realm);
            require_wtf_directory(&realm_path, "realm")?;
            require_wtf_directory(&realm_path.join(character), "character")?;
            return Ok(WtfConfig::new(wtf_path, account, realm, character));
        }
    }
    let selected = [account, realm, Some(character)];
    let [account, realm, character] = wtf_identities(&wtf_path)
        .into_iter()
        .find(|identity| (0..3).all(|part| is_selected(identity, selected, part)))
        .ok_or_else(|| {
            crate::Error::Other(format!(
                "no matching account and realm folder holds the selected WTF character {character:?}: {}",
                account_root.display()
            ))
        })?;
    Ok(WtfConfig::new(wtf_path, &account, &realm, &character))
}

fn require_wtf_directory(path: &Path, component: &str) -> crate::Result<()> {
    match std::fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(crate::Error::Other(format!(
            "selected WTF {component} is not a directory: {}",
            path.display()
        ))),
        Err(error) => Err(crate::Error::Other(format!(
            "cannot open selected WTF {component} directory {}: {error}",
            path.display()
        ))),
    }
}

pub fn default_wtf_path() -> Option<PathBuf> {
    discover_wow_resources().wtf_path
}

fn default_casc_data_path_for_root(install_root: Option<&PathBuf>) -> Option<PathBuf> {
    if let Some(path) = env_path("WOW_SIM_CASC_PATH") {
        return Some(path);
    }

    install_root
        .map(|root| root.join("Data"))
        .filter(|path| path.exists())
}

fn default_interface_path_for_root(install_root: Option<&PathBuf>) -> PathBuf {
    first_existing_path(interface_path_candidates(install_root))
        .unwrap_or_else(|| PathBuf::from("./Interface"))
}

fn default_addons_path_for_root(install_root: Option<&PathBuf>) -> PathBuf {
    first_existing_path(addons_path_candidates(install_root))
        .unwrap_or_else(|| PathBuf::from("./Interface/AddOns"))
}

fn default_wtf_path_for_root(install_root: Option<&PathBuf>) -> Option<PathBuf> {
    first_existing_path(wtf_path_candidates(install_root))
}

pub fn blizzard_ui_cache_path_label() -> String {
    crate::blizzard_ui_sync::default_cache_addons_path()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| {
            format!(
                "~/.cache/wow-ui-sim/blizzard-ui/{}/AddOns",
                crate::client_profile::ACTIVE.cache_subdir()
            )
        })
}

fn interface_path_candidates(install_root: Option<&PathBuf>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    push_env_path(&mut paths, "WOW_SIM_INTERFACE_PATH");

    for root in install_roots_for_candidates(install_root) {
        paths.extend(interface_paths_for_install_root(&root));
    }

    paths
}

fn interface_paths_for_install_root(root: &Path) -> Vec<PathBuf> {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => vec![
            root.join("_retail_/BlizzardInterfaceArt/Interface"),
            root.join("_retail_/Interface"),
            root.join("_beta_/BlizzardInterfaceArt/Interface"),
            root.join("_beta_/Interface"),
        ],
        crate::client_profile::ClientProfile::Ptr => vec![
            root.join("_ptr_/BlizzardInterfaceArt/Interface"),
            root.join("_ptr_/Interface"),
        ],
        crate::client_profile::ClientProfile::WowForever => vec![
            root.join("_classic_beta_/BlizzardInterfaceArt/Interface"),
            root.join("_classic_beta_/Interface"),
        ],
        crate::client_profile::ClientProfile::Wrath
        | crate::client_profile::ClientProfile::Mists => {
            vec![root.join("_classic_/Interface")]
        }
        crate::client_profile::ClientProfile::Era
        | crate::client_profile::ClientProfile::Anniversary => {
            vec![root.join("_classic_era_/Interface")]
        }
    }
}

#[cfg(test)]
fn addon_paths_for_install_root_with_beta(root: &Path, include_beta: bool) -> Vec<PathBuf> {
    let mut paths = vec![root.join("_retail_/Interface/AddOns")];
    if include_beta {
        paths.push(root.join("_beta_/Interface/AddOns"));
    }
    paths
}

fn wtf_path_candidates(install_root: Option<&PathBuf>) -> Vec<PathBuf> {
    // The selected folder is the only one: a missing one must not import another WTF.
    if let Some(path) = env_path(ENV_WTF_PATH) {
        return vec![path];
    }
    let mut paths = Vec::new();
    for root in install_roots_for_candidates(install_root) {
        paths.extend(wtf_paths_for_install_root(&root));
    }

    paths
}

fn wtf_paths_for_install_root(root: &Path) -> Vec<PathBuf> {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => {
            vec![root.join("_retail_/WTF"), root.join("_beta_/WTF")]
        }
        crate::client_profile::ClientProfile::Ptr => {
            vec![root.join("_ptr_/WTF")]
        }
        crate::client_profile::ClientProfile::WowForever => {
            vec![root.join("_classic_beta_/WTF")]
        }
        crate::client_profile::ClientProfile::Wrath
        | crate::client_profile::ClientProfile::Mists => {
            vec![root.join("_classic_/WTF")]
        }
        crate::client_profile::ClientProfile::Era
        | crate::client_profile::ClientProfile::Anniversary => {
            vec![root.join("_classic_era_/WTF")]
        }
    }
}

/// Account, realm and character folder name.
type WtfIdentity = [String; 3];

/// Every character folder of the WTF directory, in name order of account, realm and character.
fn wtf_identities(wtf_path: &Path) -> Vec<WtfIdentity> {
    let account_root = wtf_path.join("Account");
    let mut identities = Vec::new();
    for account in child_folder_names(&account_root) {
        let account_path = account_root.join(&account);
        for realm in child_folder_names(&account_path) {
            for character in child_folder_names(&account_path.join(&realm)) {
                identities.push([account.clone(), realm.clone(), character]);
            }
        }
    }
    identities.sort();
    identities
}

/// The first identity that agrees with the selected names. A selected name that no remaining
/// identity has does not count.
fn preferred_wtf_identity(
    mut identities: Vec<WtfIdentity>,
    selected: [Option<&str>; 3],
) -> Option<WtfIdentity> {
    for part in 0..3 {
        if identities
            .iter()
            .any(|identity| is_selected(identity, selected, part))
        {
            identities.retain(|identity| is_selected(identity, selected, part));
        }
    }
    identities.into_iter().next()
}

fn is_selected(identity: &WtfIdentity, selected: [Option<&str>; 3], part: usize) -> bool {
    selected[part].is_none_or(|name| same_folder_name(name, &identity[part]))
}

/// Windows and macOS open a folder whatever the letter case of its name is.
fn same_folder_name(one: &str, other: &str) -> bool {
    if cfg!(any(windows, target_os = "macos")) {
        one.to_lowercase() == other.to_lowercase()
    } else {
        one == other
    }
}

fn child_folder_names(parent: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().is_dir() && entry.file_name() != "SavedVariables")
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect()
}

fn env_string(var: &str) -> Option<String> {
    std::env::var_os(var)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;

    #[test]
    fn cargo_test_executables_are_recognized_in_both_target_layouts() {
        for path in [
            "/t/slot-1/debug/deps/integration-ccced392a4bbb7b9",
            "/t/slot-1/debug/build/wow-ui-sim/ccced392a4bbb7b9/out/integration-ccced392a4bbb7b9",
            "/sealed/retail/integration_02-ccced392a4bbb7b9",
        ] {
            assert!(is_cargo_test_executable_path(Path::new(path)), "{path}");
        }
        for path in [
            "/t/slot-1/debug/wow-sim",
            "/t/slot-1/debug/build/wow-ui-sim/ccced392a4bbb7b9/integration",
            "/usr/bin/wow-sim",
            "/sealed/retail/wow-sim",
        ] {
            assert!(!is_cargo_test_executable_path(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn explicit_wtf_character_resolves_exact_unicode_identity() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(
            root.path()
                .join("Account/Chosen/Test Realm/Wörkspacé-Family"),
        )
        .unwrap();
        let config = explicit_wtf_config(
            root.path().to_path_buf(),
            Some("Chosen"),
            Some("Test Realm"),
            "Wörkspacé-Family",
        )
        .unwrap();
        assert_eq!(config.account, "Chosen");
        assert_eq!(config.realm, "Test Realm");
        assert_eq!(config.character, "Wörkspacé-Family");
    }

    #[test]
    fn explicit_wtf_character_does_not_fall_back_to_another_character() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("Account/Chosen/Realm/OtherCharacter")).unwrap();
        let error = explicit_wtf_config(
            root.path().to_path_buf(),
            Some("Chosen"),
            Some("Realm"),
            "MissingCharacter",
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("character"), "{error}");
        assert!(error.contains("MissingCharacter"), "{error}");
    }

    #[test]
    fn explicit_wtf_account_and_realm_do_not_fall_back_to_other_directories() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("Account/OtherAccount/OtherRealm/Hero")).unwrap();
        for (account, realm, component, selected) in [
            ("MissingAccount", "OtherRealm", "account", "MissingAccount"),
            ("OtherAccount", "MissingRealm", "realm", "MissingRealm"),
        ] {
            let error = explicit_wtf_config(
                root.path().to_path_buf(),
                Some(account),
                Some(realm),
                "Hero",
            )
            .unwrap_err()
            .to_string();
            assert!(error.contains(component), "{error}");
            assert!(error.contains(selected), "{error}");
        }
    }

    #[test]
    fn explicit_wtf_character_rejects_missing_roots_and_non_directory_components() {
        let root = tempfile::tempdir().unwrap();
        let missing = root.path().join("MissingWTF");
        let error = explicit_wtf_config(missing, Some("Chosen"), Some("Realm"), "Hero")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("root") && error.contains("MissingWTF"),
            "{error}"
        );

        let realm = root.path().join("Account/Chosen/Realm");
        std::fs::create_dir_all(&realm).unwrap();
        std::fs::write(realm.join("Hero"), b"not a directory").unwrap();
        let error = explicit_wtf_config(
            root.path().to_path_buf(),
            Some("Chosen"),
            Some("Realm"),
            "Hero",
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("character") && error.contains("not a directory"),
            "{error}"
        );
    }

    #[test]
    fn explicit_wtf_character_keeps_discovery_for_unspecified_account_and_realm() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("Account/OnlyAccount/OnlyRealm/Hero")).unwrap();
        let config = explicit_wtf_config(root.path().to_path_buf(), None, None, "Hero").unwrap();
        assert_eq!(config.account, "OnlyAccount");
        assert_eq!(config.realm, "OnlyRealm");
        assert_eq!(config.character, "Hero");
    }

    #[test]
    fn explicit_addon_roots_keep_order_and_deduplicate_existing_paths() {
        let temp = tempfile::tempdir().unwrap();
        let first = temp.path().join("first");
        let second = temp.path().join("second");
        std::fs::create_dir(&first).unwrap();
        std::fs::create_dir(&second).unwrap();
        let duplicate = first.join(".");
        assert_eq!(
            find_addons_paths(&[second.clone(), first.clone(), duplicate]),
            vec![second, first]
        );
    }

    #[test]
    fn missing_explicit_addon_roots_do_not_restore_default_discovery() {
        let temp = tempfile::tempdir().unwrap();
        assert!(find_addons_paths(&[temp.path().join("missing")]).is_empty());
    }

    #[test]
    #[cfg(feature = "client-wowforever")]
    fn wowforever_profile_uses_classic_beta_install_paths_only() {
        let root = Path::new("/wow");
        assert_eq!(
            addon_paths_for_install_root(root),
            vec![root.join("_classic_beta_/Interface/AddOns")]
        );
        assert_eq!(
            wtf_paths_for_install_root(root),
            vec![root.join("_classic_beta_/WTF")]
        );
        assert_eq!(
            interface_paths_for_install_root(root),
            vec![
                root.join("_classic_beta_/BlizzardInterfaceArt/Interface"),
                root.join("_classic_beta_/Interface"),
            ]
        );
        assert_eq!(
            blizzard_interface_art_root_for_install_root(root),
            Some(root.join("_classic_beta_/BlizzardInterfaceArt"))
        );
    }

    #[test]
    fn bundled_addons_candidates_include_macos_app_resources() {
        let exe_path = Path::new("/Applications/WoW Sim.app/Contents/MacOS/wow-sim");

        let candidates = bundled_addons_path_candidates_for_exe(exe_path);

        assert!(
            candidates.contains(&PathBuf::from(
                "/Applications/WoW Sim.app/Contents/Resources/Interface/AddOns"
            )),
            "{candidates:#?}"
        );
    }

    #[test]
    fn wtf_and_interface_folders_come_only_from_installations() {
        let install_root = PathBuf::from("/tmp/wow-install");

        let mut candidates = wtf_path_candidates(Some(&install_root));
        candidates.extend(interface_path_candidates(Some(&install_root)));

        assert!(candidates[0].starts_with(&install_root));
        for path in candidates {
            assert!(
                path.starts_with(&install_root)
                    || path
                        .components()
                        .any(|part| part.as_os_str() == "World of Warcraft"),
                "{path:?}"
            );
        }
    }

    #[test]
    #[cfg(feature = "client-mists")]
    fn mists_wtf_candidates_use_classic_install_flavor_only() {
        let install_root = PathBuf::from("/tmp/wow-install");

        let candidates = wtf_paths_for_install_root(&install_root);

        assert_eq!(candidates.as_slice(), &[install_root.join("_classic_/WTF")]);
    }

    #[test]
    #[cfg(feature = "client-ptr")]
    fn ptr_wtf_candidates_use_ptr_install_flavor_only() {
        let install_root = PathBuf::from("/tmp/wow-install");

        let candidates = wtf_paths_for_install_root(&install_root);

        assert_eq!(candidates.as_slice(), &[install_root.join("_ptr_/WTF")]);
    }

    #[test]
    #[cfg(feature = "client-ptr")]
    fn ptr_interface_candidates_use_ptr_install_flavor() {
        let install_root = PathBuf::from("/tmp/wow-install");

        let candidates = interface_paths_for_install_root(&install_root);

        assert_eq!(
            candidates.as_slice(),
            &[
                install_root.join("_ptr_/BlizzardInterfaceArt/Interface"),
                install_root.join("_ptr_/Interface"),
            ]
        );
    }

    #[test]
    fn addon_candidates_do_not_mix_beta_addons_into_retail_loads() {
        let install_root = PathBuf::from("/tmp/wow-install");

        let candidates = addon_paths_for_install_root_with_beta(&install_root, false);

        assert_eq!(
            candidates.as_slice(),
            &[install_root.join("_retail_/Interface/AddOns")]
        );
    }

    #[test]
    fn addon_candidates_can_include_beta_addons_when_requested() {
        let install_root = PathBuf::from("/tmp/wow-install");

        let candidates = addon_paths_for_install_root_with_beta(&install_root, true);

        assert_eq!(
            candidates.as_slice(),
            &[
                install_root.join("_retail_/Interface/AddOns"),
                install_root.join("_beta_/Interface/AddOns"),
            ]
        );
    }

    fn wtf_with_characters(characters: &[&str]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for character in characters {
            std::fs::create_dir_all(root.path().join("Account").join(character)).unwrap();
        }
        root
    }

    fn chosen(root: &tempfile::TempDir, selected: [Option<&str>; 3]) -> Option<String> {
        preferred_wtf_identity(wtf_identities(root.path()), selected).map(|names| names.join("/"))
    }

    #[test]
    fn wtf_discovery_takes_the_first_complete_identity_in_name_order() {
        let root = wtf_with_characters(&[
            "ACCOUNT2/Realm A/Alpha",
            "ACCOUNT1/Realm B/Alpha",
            "ACCOUNT1/Realm A/Beta",
            "ACCOUNT1/Realm A/Alpha",
            "ACCOUNT1/Realm A/SavedVariables",
            "ACCOUNT1/SavedVariables/Alpha",
            "ACCOUNT0/Realm A",
        ]);
        assert_eq!(chosen(&root, [None; 3]).unwrap(), "ACCOUNT1/Realm A/Alpha");
    }

    #[test]
    fn each_wtf_name_selects_alone() {
        let root = wtf_with_characters(&["ONE/East/Alpha", "ONE/West/Beta", "TWO/North/Gamma"]);
        for (selected, expected) in [
            ([Some("TWO"), None, None], "TWO/North/Gamma"),
            ([None, Some("West"), None], "ONE/West/Beta"),
            ([None, Some("North"), None], "TWO/North/Gamma"),
            ([None, None, Some("Gamma")], "TWO/North/Gamma"),
            ([Some("ONE"), Some("Absent"), None], "ONE/East/Alpha"),
        ] {
            assert_eq!(chosen(&root, selected).unwrap(), expected, "{selected:?}");
        }
    }

    #[test]
    fn a_wtf_folder_without_a_character_gives_no_identity() {
        let cases: [&[&str]; 3] = [&[], &["ONE"], &["ONE/SavedVariables", "ONE/East"]];
        for characters in cases {
            let root = wtf_with_characters(characters);
            assert_eq!(chosen(&root, [Some("ONE"), None, Some("Alpha")]), None);
        }
    }

    #[test]
    fn explicit_wtf_character_is_found_without_account_and_realm() {
        let root = wtf_with_characters(&["ONE/East/Alpha", "TWO/North/Gamma"]);
        let explicit = |account, realm, character| {
            explicit_wtf_config(root.path().to_path_buf(), account, realm, character)
        };
        for (account, realm) in [(None, None), (Some("TWO"), None), (None, Some("North"))] {
            let config = explicit(account, realm, "Gamma").unwrap();
            assert_eq!((&*config.account, &*config.realm), ("TWO", "North"));
        }
        for (account, realm) in [(Some("ONE"), None), (None, Some("East"))] {
            let error = explicit(account, realm, "Gamma").err().unwrap().to_string();
            assert!(error.contains("Gamma"), "{error}");
        }
    }

    #[test]
    #[cfg(feature = "client-mists")]
    fn mists_addon_candidates_use_classic_install_flavor_only() {
        let root = Path::new("/tmp/wow-install");
        assert_eq!(
            addon_paths_for_install_root(root),
            vec![root.join("_classic_/Interface/AddOns")]
        );
    }

    #[test]
    #[cfg(feature = "client-ptr")]
    fn ptr_addon_candidates_use_ptr_install_flavor_only() {
        let root = Path::new("/tmp/wow-install");
        assert_eq!(
            addon_paths_for_install_root(root),
            vec![root.join("_ptr_/Interface/AddOns")]
        );
    }
}
