//! Default filesystem discovery for local WoW resources.

pub use sim_base::paths::blizzard_interface_art_root_for_install_root;
pub(crate) use sim_base::paths::bundled_addons_path_candidates;
pub use sim_base::paths::default_addons_paths;
pub use sim_base::paths::default_session_wtf_path;
pub use sim_base::paths::exclusive_addons_path_enabled;
pub use sim_base::paths::find_case_insensitive;
pub use sim_system::paths::WowResourcePaths;
use sim_system::paths::blizzard_ui_cache_path_label;
pub use sim_system::paths::default_casc_data_path;
pub use sim_system::paths::default_interface_path;
pub use sim_system::paths::default_textures_path;
pub use sim_system::paths::default_wtf_config;
pub use sim_system::paths::default_wtf_path;
pub use sim_system::paths::discover_wow_resources;
pub use sim_system::paths::find_addons_paths;
pub use sim_system::paths::try_default_wtf_config;
pub use sim_system::paths::wtf_identity_rule;
use std::path::PathBuf;

/// Blizzard UI addon root used by local benchmarks and dev binaries.
pub fn default_blizzard_ui_addons_path() -> crate::Result<PathBuf> {
    if let Some(cache_path) = crate::blizzard_ui_sync::cached_blizzard_ui_addons_path() {
        return Ok(cache_path);
    }
    Err(crate::Error::Other(format!(
        "missing Blizzard UI cache at {}; run `wow-cli casc sync-blizzard-ui`",
        blizzard_ui_cache_path_label()
    )))
}

/// Find only the bundled test framework, without exposing other bundled addons.
pub fn find_bundled_test_framework_toc() -> Option<PathBuf> {
    bundled_addons_path_candidates()
        .into_iter()
        .find_map(|root| crate::loader::find_toc_file(&root.join("TestFramework")))
}

#[cfg(test)]
mod tests {

    const SESSION_PROBE: &str = "WOW_SIM_TEST_SESSION_PROBE";

    #[test]
    fn default_test_sessions_clean_up_after_child_exit() {
        if let Ok(probe) = std::env::var(SESSION_PROBE) {
            write_default_test_session(&probe);
            return;
        }
        let first = spawn_default_test_session("env");
        let second = spawn_default_test_session("cvar");
        assert_eq!(
            [first, second],
            [0, 0],
            "session directories survived child exit"
        );
    }

    fn write_default_test_session(probe: &str) {
        if probe == "env" {
            let env = crate::lua_api::WowLuaEnv::new().unwrap();
            env.exec("SetCVar('Sound_MasterVolume', '0.42')").unwrap();
            assert!(
                env.state()
                    .borrow()
                    .session_wtf_path
                    .join("cvars.json")
                    .is_file()
            );
        } else {
            let cvars = crate::cvars::CVarStorage::new();
            assert!(cvars.set("Sound_MasterVolume", "0.73"));
            let root = std::env::temp_dir();
            assert!(
                std::fs::read_dir(root)
                    .unwrap()
                    .any(|e| { e.unwrap().path().join("cvars.json").is_file() })
            );
        }
    }

    fn spawn_default_test_session(probe: &str) -> usize {
        let temp = tempfile::tempdir().unwrap();
        let xdg = tempfile::tempdir().unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "paths::tests::default_test_sessions_clean_up_after_child_exit",
            ])
            .env(SESSION_PROBE, probe)
            .env("TMPDIR", temp.path())
            .env("TEMP", temp.path())
            .env("TMP", temp.path())
            .env("XDG_DATA_HOME", xdg.path())
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        std::fs::read_dir(temp.path()).unwrap().count()
    }
}
