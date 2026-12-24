//! Full game UI selected by the profile's real TOCs, with supplied Lua inputs.

use crate::common::blizzard_addon_harness as harness;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

pub fn load_selected_game_ui(inputs: &str, required_addons: &[&str]) -> WowLuaEnv {
    load_selected_game_ui_with(inputs, required_addons, |_| {})
}

/// [`load_selected_game_ui`] with a step after the Blizzard UI and before the
/// startup events, where the client loads user addons.
pub fn load_selected_game_ui_with(
    inputs: &str,
    required_addons: &[&str],
    before_startup: impl FnOnce(&WowLuaEnv),
) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let screen = ScreenKind::Game;
    env.set_screen_mode(screen);
    env.set_screen_size(1024.0, 768.0);
    wow_ui_sim::xml::register_intrinsic_templates();
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    let addons = wow_ui_sim::loader::discover_blizzard_addons_for_screen(&ui, screen);
    env.exec(inputs).unwrap();
    crate::common::load_profile_framexml(&env);
    // Wrath has the frames of `Blizzard_FrameXML` in that separate tree.
    let separate_framexml = wow_ui_sim::client_profile::blizzard_ui_framexml_toc().is_some();
    // Classic `Blizzard_UIParentPanelManager` is only a `LoadWith` follower of UIParent.
    harness::register_load_with_followers(&env, &ui);
    harness::load_discovered_blizzard_addons_into_env(&env, addons.clone());
    crate::common::load_startup_addon_bootstrap(&env, &ui, "Blizzard_PlayerSpells");
    for required in required_addons {
        assert!(
            addons.iter().any(|(name, _)| name.as_str() == *required)
                || (separate_framexml && *required == "Blizzard_FrameXML"),
            "{required} must be selected"
        );
    }
    crate::common::load_startup_bootstraps(&env);
    before_startup(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, screen);
    env
}
