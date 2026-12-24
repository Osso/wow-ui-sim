//! `C_Club` calls of the stock Classic Communities UI.
#![cfg(classic_client_api)]

use wow_ui_sim::loader::{discover_blizzard_startup_addons_for_screen, load_startup_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn load_game_ui() -> WowLuaEnv {
    let ui = crate::common::blizzard_ui_dir();
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
            .unwrap_or_else(|error| panic!("load {:?}: {error}", addon.toc_path));
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

#[test]
fn add_community_dialog_follows_the_allowed_club_types() {
    let env = load_game_ui();
    env.exec(
        r#"
        CommunitiesAddDialog:SetAttribute("setshown", true)
        assert(CommunitiesAddDialog.CreateBattleNetGroupButton:IsEnabled())
        CommunitiesAddDialog:SetAttribute("setshown", false)
        A_Admin.SetClubTypeAllowed(Enum.ClubType.BattleNet, false)
        CommunitiesAddDialog:SetAttribute("setshown", true)
        assert(not CommunitiesAddDialog.CreateBattleNetGroupButton:IsEnabled())
        "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn selecting_a_stream_requests_automatic_view_marker_advance() {
    let env = load_game_ui();
    env.exec(
        r#"
        A_Admin.SetGuildInfo("Vault Keepers", "Officer", 3)
        assert(LoadAddOn("Blizzard_Communities"))
        CommunitiesFrame.selectedClubId = "guild-0"
        CommunitiesFrame:SelectStream("guild-0", 1, true)
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let expected = Some(("guild-0".to_string(), 1));
    assert_eq!(state.clubs.auto_advance_stream, expected);
    assert_eq!(state.lua_errors, Vec::<String>::new());
}

#[test]
fn the_guild_window_opens_and_closes_without_a_lua_error() {
    let env = load_game_ui();
    env.exec(
        r#"
        A_Admin.SetGuildInfo("Vault Keepers", "Officer", 3)
        ToggleGuildFrame()
        assert(CommunitiesFrame:IsShown(), "opened")
        "#,
    )
    .unwrap();
    // The window reads its club and stream in the next frame.
    env.fire_on_update(0.1).unwrap();
    env.process_timers().unwrap();
    env.exec("ToggleGuildFrame() assert(not CommunitiesFrame:IsShown(), 'closed')")
        .unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}
