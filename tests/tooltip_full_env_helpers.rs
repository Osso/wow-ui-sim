// Shared test helpers. Individual test binaries that `mod` this file use
// a subset of the helpers, so per-binary dead_code warnings are expected.
#![allow(dead_code)]

use crate::common::panel_fixtures::{fire_startup_events, seed_addon_search_paths};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

pub fn setup_full_env() -> WowLuaEnv {
    let env = load_full_env_without_post_load();
    env.apply_post_load_workarounds();
    if ACTIVE == ClientProfile::Wrath {
        wow_ui_sim::startup::fire_startup_events(&env);
        return env;
    }
    fire_startup_events(&env);
    refresh_aura_frames(&env);
    wow_ui_sim::startup::process_pending_timers(&env);
    wow_ui_sim::startup::run_extra_update_ticks(&env, 3);
    env
}

pub fn load_full_env_without_post_load() -> WowLuaEnv {
    load_full_env_without_post_load_with_addon_hook(|_, _| {})
}

pub fn load_full_env_without_post_load_with_addon_hook(
    mut before_addon_load: impl FnMut(&WowLuaEnv, &str),
) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    seed_addon_search_paths(&env);
    crate::common::load_game_startup_inventory_with(&env, |env, addon| {
        before_addon_load(env, &addon.name);
    });
    env
}

pub fn refresh_aura_frames(env: &WowLuaEnv) {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        // Wrath FrameXML/BuffFrame.lua:80 exposes a global update function.
        env.exec("BuffFrame_Update()")
            .expect("Failed to refresh the original Wrath BuffFrame");
        return;
    }
    env.exec(
        r#"
        assert(BuffFrame, "BuffFrame should exist")
        assert(BuffFrame.UpdateAuras, "BuffFrame should expose UpdateAuras")
        local updateInfo = { isFullUpdate = true }
        if BuffFrame:IsEventRegistered("UNIT_AURA") and BuffFrame:GetScript("OnEvent") then
            BuffFrame:GetScript("OnEvent")(BuffFrame, "UNIT_AURA", "player", updateInfo)
        end
        BuffFrame:UpdateAuras()
        BuffFrame:Update()
        "#,
    )
    .expect("Failed to refresh BuffFrame after seeding buffs");
}
