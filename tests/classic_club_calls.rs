//! `C_Club` calls of the stock Classic Communities UI.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn load_game_ui() -> WowLuaEnv {
    let ui = crate::common::blizzard_ui_dir();
    let env = WowLuaEnv::new().expect("Lua environment");
    env.state().borrow_mut().addon_base_paths = vec![ui];
    wow_ui_sim::xml::register_intrinsic_templates();
    crate::common::load_game_startup_inventory(&env);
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

/// Era and Anniversary set `useClassicGuildUI`, so `ToggleGuildFrame` opens the friends window.
#[test]
fn the_guild_window_opens_and_closes_without_a_lua_error() {
    let env = load_game_ui();
    let (window, other) = if cfg!(vanilla_client_api) {
        ("FriendsFrame", "CommunitiesFrame")
    } else {
        ("CommunitiesFrame", "FriendsFrame")
    };
    env.exec(&format!(
        r#"
        A_Admin.SetGuildInfo("Vault Keepers", "Officer", 3)
        ToggleGuildFrame()
        assert({window}:IsShown(), "opened")
        assert(not ({other} and {other}:IsShown()), "the other window stays closed")
        "#
    ))
    .unwrap();
    // The window reads its club and stream in the next frame.
    env.fire_on_update(0.1).unwrap();
    env.process_timers().unwrap();
    env.exec(&format!(
        "ToggleGuildFrame() assert(not {window}:IsShown(), 'closed')"
    ))
    .unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

/// `Classic/FriendsFrame.lua:2546,2679-2686`: the Accept button stores the typed text.
#[cfg(vanilla_client_api)]
#[test]
fn the_guild_control_window_stores_the_gold_limit_of_the_selected_rank() {
    let env = load_game_ui();
    env.exec(
        r#"
        A_Admin.SetGuildInfo("Vault Keepers", "Officer", 3)
        ToggleGuildFrame()
        GuildControlPopupFrame:Show()
        GuildControlPopupFrameDropdownButton_ClickedRank(2)
        SetGuildBankWithdrawGoldLimit(5)
        assert(GetGuildBankWithdrawGoldLimit() == 5, "a number")
        GuildControlWithdrawGoldEditBox:SetText("8")
        GuildControlPopupAcceptButton:Enable()
        GuildControlPopupAcceptButton:Click()
        assert(GetGuildBankWithdrawGoldLimit() == 8, "the text of the edit box")
        GuildControlPopupFrameDropdownButton_ClickedRank(1)
        assert(GetGuildBankWithdrawGoldLimit() == 0, "another rank has its own limit")
        "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}
