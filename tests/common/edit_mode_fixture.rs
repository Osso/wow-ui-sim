//! Edit Mode WTF input shared by the app and by full-UI test environments.

use wow_ui_sim::saved_variables::WtfConfig;

/// Account cache with the saved layouts "Ultrawide" and "Widescreen".
pub const ACCOUNT_CACHE: &str = if cfg!(feature = "client-wowforever") {
    include_str!("../fixtures/frame_position_replay/edit-mode-cache-account-forever.txt")
} else {
    include_str!("../fixtures/frame_position_replay/edit-mode-cache-account.txt")
};

/// Write the caches of a character that has an active layout. `slots` holds
/// one combined preset-plus-saved layout index per specialization.
pub fn write_edit_mode_caches(config: &WtfConfig, slots: &str) {
    let character = config.edit_mode_character_cache_file();
    std::fs::create_dir_all(character.parent().expect("character directory"))
        .expect("create Edit Mode cache tree");
    std::fs::write(config.edit_mode_account_cache_file(), ACCOUNT_CACHE)
        .expect("write Edit Mode account cache");
    std::fs::write(character, slots).expect("write Edit Mode character cache");
}
