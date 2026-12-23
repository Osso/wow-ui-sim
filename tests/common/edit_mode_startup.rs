//! Saved Edit Mode layout for full-UI test environments.

use super::edit_mode_fixture;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::{SavedVariablesManager, WtfConfig};

/// Select the Modern preset through the production WTF cache import, as for a
/// character that has logged in before. Empty-cache tests must not call this.
pub fn load_edit_mode_startup_fixture(env: &WowLuaEnv) {
    if !cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        return;
    }
    let root = tempfile::tempdir().expect("create Edit Mode WTF fixture");
    let config = WtfConfig::new(root.path().join("WTF"), "Account", "Realm", "Character");
    edit_mode_fixture::write_edit_mode_caches(&config, "1 1 1 1 1\0");
    let mut manager = SavedVariablesManager::with_storage_dir(root.path().join("storage"));
    manager.set_wtf_config(config);
    let loaded = env
        .loader_env()
        .with_state(|state| manager.load_edit_mode_cache(state))
        .expect("import Edit Mode startup fixture");
    assert!(loaded, "Edit Mode startup fixture must be imported");
}
