//! Default filesystem discovery for local WoW resources.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
const ENV_INCLUDE_BETA_ADDONS: &str = "WOW_SIM_INCLUDE_BETA_ADDONS";

/// Default writable session state, separate from the read-only WoW WTF import.
pub fn default_session_wtf_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("wow-sim")
}

/// Own only directories allocated by the automatic Cargo-test path.
pub(crate) struct TestSessionDirectory {
    path: PathBuf,
    owner_pid: u32,
}

impl Drop for TestSessionDirectory {
    fn drop(&mut self) {
        if self.owner_pid != std::process::id() {
            return;
        }
        if let Err(error) = std::fs::remove_dir_all(&self.path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            eprintln!(
                "remove test session directory {}: {error}",
                self.path.display()
            );
        }
    }
}

/// Preserve automatic isolation for legacy default constructors in test binaries.
/// Explicit runtime constructors always use the directory supplied by their caller.
pub(crate) fn default_constructor_session_wtf_path() -> (PathBuf, Option<TestSessionDirectory>) {
    // Unit tests of the core are tests in any directory. `cfg!(test)` is only true in the crate under test.
    let in_test_binary = cfg!(test)
        || std::env::current_exe().ok().is_some_and(|path| {
            is_cargo_test_executable_path(&path) || is_core_unit_test_program(&path)
        });
    if in_test_binary {
        let directory = create_test_session_directory();
        return (directory.path.clone(), Some(directory));
    }
    (default_session_wtf_path(), None)
}

fn create_test_session_directory() -> TestSessionDirectory {
    static NEXT_TEST_SESSION_ID: AtomicU64 = AtomicU64::new(1);
    let owner_pid = std::process::id();
    let temp = std::env::temp_dir();
    loop {
        let id = NEXT_TEST_SESSION_ID.fetch_add(1, Ordering::Relaxed);
        let path = temp.join(format!("wow-sim-session-{owner_pid}-{id}"));
        match std::fs::create_dir(&path) {
            Ok(()) => return TestSessionDirectory { path, owner_pid },
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("create test session directory {}: {error}", path.display()),
        }
    }
}

/// Cargo writes un-uplifted executables (including every test harness) to
/// `<profile>/deps/` (legacy layout) or `<profile>/build/<pkg>/<hash>/out/`
/// (build-dir layout, Cargo 1.100). Uplifted binaries such as `<profile>/wow-sim` match neither.
/// A copy in another directory keeps its name with the hash of Cargo.
pub fn is_cargo_test_executable_path(path: &Path) -> bool {
    if has_cargo_hash(path) {
        return true;
    }
    // Ancestor directory names: [parent, <hash>, <pkg>, build].
    let names: Vec<_> = path
        .ancestors()
        .skip(1)
        .take(4)
        .map(Path::file_name)
        .collect();
    let name_is = |index: usize, expected: &str| {
        names.get(index).copied().flatten() == Some(expected.as_ref())
    };
    name_is(0, "deps") || (name_is(0, "out") && name_is(3, "build"))
}

/// `integration-ccced392a4bbb7b9`: the 16 hexadecimal digits that Cargo adds to the name.
fn has_cargo_hash(path: &Path) -> bool {
    path.file_stem()
        .and_then(|name| name.to_str())
        .and_then(|name| name.rsplit_once('-'))
        .is_some_and(|(_, hash)| {
            hash.len() == 16 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

/// Find a directory entry case-insensitively.
pub fn find_case_insensitive(dir: &Path, name: &str) -> Option<PathBuf> {
    let name_lower = name.to_lowercase();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().to_lowercase() == name_lower {
                return Some(entry.path());
            }
        }
    }
    None
}

pub fn exclusive_addons_path_enabled() -> bool {
    std::env::var("WOW_SIM_ADDONS_PATH_EXCLUSIVE")
        .is_ok_and(|value| value == "1" || value.eq_ignore_ascii_case("true"))
}

pub fn default_addons_paths() -> Vec<PathBuf> {
    if exclusive_addons_path_enabled() {
        return existing_unique_paths(env_path("WOW_SIM_ADDONS_PATH").into_iter().collect());
    }
    let install_root = first_existing_path(wow_install_roots());
    existing_unique_paths(addons_path_candidates(install_root.as_ref()))
}

pub fn blizzard_interface_art_root_for_install_root(root: &Path) -> Option<PathBuf> {
    let path = match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => root.join("_retail_/BlizzardInterfaceArt"),
        crate::client_profile::ClientProfile::Ptr => root.join("_ptr_/BlizzardInterfaceArt"),
        crate::client_profile::ClientProfile::WowForever => {
            root.join("_classic_beta_/BlizzardInterfaceArt")
        }
        crate::client_profile::ClientProfile::Wrath
        | crate::client_profile::ClientProfile::Mists => {
            root.join("_classic_/BlizzardInterfaceArt")
        }
        crate::client_profile::ClientProfile::Era
        | crate::client_profile::ClientProfile::Anniversary => {
            root.join("_classic_era_/BlizzardInterfaceArt")
        }
    };
    Some(path)
}

pub fn addons_path_candidates(install_root: Option<&PathBuf>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    push_env_path(&mut paths, "WOW_SIM_ADDONS_PATH");
    paths.push(PathBuf::from("./Interface/AddOns"));
    paths.extend(bundled_addons_path_candidates());

    for root in install_roots_for_candidates(install_root) {
        paths.extend(addon_paths_for_install_root(&root));
    }

    paths
}

pub fn bundled_addons_path_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(exe_path) = std::env::current_exe() {
        paths.extend(bundled_addons_path_candidates_for_exe(&exe_path));
    }
    paths.push(PathBuf::from(env!("WOW_UI_SIM_SOURCE_ROOT")).join("Interface/AddOns"));
    paths
}

pub fn bundled_addons_path_candidates_for_exe(exe_path: &Path) -> Vec<PathBuf> {
    let Some(exe_dir) = exe_path.parent() else {
        return Vec::new();
    };

    let mut paths = vec![exe_dir.join("Interface/AddOns")];
    if let Some(resources_dir) = macos_app_resources_dir(exe_dir) {
        paths.push(resources_dir.join("Interface/AddOns"));
    }

    paths
}

fn macos_app_resources_dir(exe_dir: &Path) -> Option<PathBuf> {
    let contents_dir = exe_dir.parent()?;
    if exe_dir.file_name()? != "MacOS" {
        return None;
    }
    if contents_dir.file_name()? != "Contents" {
        return None;
    }

    Some(contents_dir.join("Resources"))
}

pub fn addon_paths_for_install_root(root: &Path) -> Vec<PathBuf> {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => {
            let mut paths = vec![root.join("_retail_/Interface/AddOns")];
            if include_beta_addons() {
                paths.push(root.join("_beta_/Interface/AddOns"));
            }
            paths
        }
        crate::client_profile::ClientProfile::Ptr => {
            vec![root.join("_ptr_/Interface/AddOns")]
        }
        crate::client_profile::ClientProfile::WowForever => {
            vec![root.join("_classic_beta_/Interface/AddOns")]
        }
        crate::client_profile::ClientProfile::Wrath
        | crate::client_profile::ClientProfile::Mists => {
            vec![root.join("_classic_/Interface/AddOns")]
        }
        crate::client_profile::ClientProfile::Era
        | crate::client_profile::ClientProfile::Anniversary => {
            vec![root.join("_classic_era_/Interface/AddOns")]
        }
    }
}

fn include_beta_addons() -> bool {
    std::env::var_os(ENV_INCLUDE_BETA_ADDONS).is_some_and(|value| {
        let value = value.to_string_lossy();
        value != "0" && !value.eq_ignore_ascii_case("false")
    })
}

pub fn install_roots_for_candidates(install_root: Option<&PathBuf>) -> Vec<PathBuf> {
    install_root
        .cloned()
        .into_iter()
        .chain(wow_install_roots())
        .collect()
}

pub fn wow_install_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    push_env_path(&mut roots, "WOW_SIM_WOW_PATH");

    if cfg!(windows) {
        roots.push(PathBuf::from(r"C:\World of Warcraft"));
        roots.push(PathBuf::from(r"C:\Program Files (x86)\World of Warcraft"));
        roots.push(PathBuf::from(r"C:\Program Files\World of Warcraft"));
    } else {
        roots.push(PathBuf::from("/syncthing/World of Warcraft"));
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join("Games/World of Warcraft"));
            roots.push(home.join("World of Warcraft"));
        }
    }

    roots
}

pub fn first_existing_path(paths: Vec<PathBuf>) -> Option<PathBuf> {
    paths
        .into_iter()
        .find_map(|path| path.exists().then(|| path.canonicalize().unwrap_or(path)))
}

pub fn existing_unique_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut unique = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for path in paths.into_iter().filter(|path| path.exists()) {
        let key = path.canonicalize().unwrap_or_else(|_| path.clone());
        if seen.insert(key) {
            unique.push(path);
        }
    }

    unique
}

pub fn push_env_path(paths: &mut Vec<PathBuf>, var: &str) {
    if let Some(path) = env_path(var) {
        paths.push(path);
    }
}

pub fn env_path(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// `<library>-<16 hex digits>`: the name that Cargo gives to the unit tests of a library.
fn is_core_unit_test_program(path: &Path) -> bool {
    const LIBRARIES: [&str; 10] = [
        "wow_ui_sim_core",
        "sim_base",
        "sim_system",
        "sim_combat",
        "sim_loading",
        "sim_items",
        "sim_social",
        "sim_frames",
        "sim_quests",
        "sim_housing",
    ];
    path.file_stem()
        .and_then(|name| name.to_str())
        .and_then(|name| name.rsplit_once('-'))
        .is_some_and(|(library, hash)| {
            LIBRARIES.contains(&library)
                && hash.len() == 16
                && hash.bytes().all(|digit| digit.is_ascii_hexdigit())
        })
}

#[cfg(test)]
mod unit_test_program_tests {
    use super::is_core_unit_test_program;
    use std::path::Path;

    #[test]
    fn unit_test_programs_of_the_core_are_known_by_name() {
        for name in [
            "wow_ui_sim_core-ccced392a4bbb7b9",
            "sim_system-ccced392a4bbb7b9",
        ] {
            assert!(
                is_core_unit_test_program(&Path::new("/sealed").join(name)),
                "{name}"
            );
        }
        for name in [
            "wow-sim",
            "sim_gui-ccced392a4bbb7b9",
            "integration_00-ccced392a4bbb7b9",
            "sim_base-old",
        ] {
            assert!(
                !is_core_unit_test_program(&Path::new("/sealed").join(name)),
                "{name}"
            );
        }
    }
}
