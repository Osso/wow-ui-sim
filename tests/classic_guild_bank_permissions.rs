//! Guild bank tab permissions behind the stock Classic guild control popup.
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

const SHOW_AND_SAVE_PERMISSIONS_SCRIPT: &str = r##"
A_Admin.SetGuildInfo("Vault Keepers", "Officer", 3)
A_Admin.SetGuildBankRankPermissions(2, 0, {3,0,0,0,0,0}, {5,0,0,0,0,0}, false)
GuildControlSetRank(2)
ClearPendingGuildBankPermissions()
GuildControlPopupFrameTabPermissions.selectedTab = 1
local filled, problem = pcall(GuildControlPopupframe_UpdateItemWithdrawalOptions, false, false)
if STOCK_TAB_LOOP_FAILS then
    assert(not filled and problem:find("FriendsFrame.lua:2637: attempt to index local 'tab' (a nil value)", 1, true), problem)
    assert(MAX_GUILDBANK_TABS == 8 and GuildBankTabPermissionsTab6 and not GuildBankTabPermissionsTab7)
else
    assert(filled, problem)
end
assert(GuildControlTabPermissionsViewTab:GetChecked())
assert(GuildControlTabPermissionsDepositItems:GetChecked())
assert(not GuildControlTabPermissionsUpdateText:GetChecked())
assert(GuildControlWithdrawItemsEditBox:GetText() == "5")

SetPendingGuildBankTabPermissions(1, GuildControlTabPermissionsDepositItems:GetID(), false)
SetPendingGuildBankTabPermissions(1, GuildControlTabPermissionsUpdateText:GetID(), true)
SetPendingGuildBankTabWithdraw(1, 9)
SavePendingGuildBankTabPermissions()
local view, deposit, edit, withdrawals = GetGuildBankTabPermissions(1)
assert(view and not deposit and edit and withdrawals == 9)
"##;

const READ_PERMISSION_SHAPES_SCRIPT: &str = r##"
-- Clean-room answer 197: booleans, false for a tab outside 1..8, usage for a non-number.
local view, deposit = GetGuildBankTabPermissions(1)
assert(view == true and deposit == false and select("#", GetGuildBankTabPermissions(9)) == 4)
local a, b, c, d = GetGuildBankTabPermissions(9)
assert(a == false and b == false and c == false and d == 0)
local ok, message = pcall(GetGuildBankTabPermissions, "x")
assert(not ok and message:find("Usage: GetGuildBankTabPermissions(tab)", 1, true), message)
"##;

#[test]
fn guild_control_popup_shows_and_saves_the_selected_rank_tab_permissions() {
    let env = load_game_ui();
    // Stock error of Mists: FriendsFrame.lua:2615 counts to MAX_GUILDBANK_TABS, which is 8
    // (Mists/Constants.lua:144), but FriendsFrame.xml has 6 tab buttons. The loop comes after
    // the check boxes and the edit box are filled.
    let stock_loop_fails = cfg!(feature = "client-mists");
    env.exec(&format!("STOCK_TAB_LOOP_FAILS = {stock_loop_fails}"))
        .unwrap();
    env.exec(SHOW_AND_SAVE_PERMISSIONS_SCRIPT).unwrap();
    env.exec(READ_PERMISSION_SHAPES_SCRIPT).unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn rank_writes_make_the_permission_record_of_a_rank_without_one() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        GuildControlSetRank(2)
        SetGuildBankTabPermissions(1, 2, true)
        SetGuildBankTabItemWithdraw(1, 9)
        local view, deposit, edit, withdrawals = GetGuildBankTabPermissions(1)
        assert(view == false and deposit == true and edit == false and withdrawals == 9)
        local otherView, otherDeposit, _, otherWithdrawals = GetGuildBankTabPermissions(2)
        assert(otherView == false and otherDeposit == false and otherWithdrawals == 0)
        "#,
    )
    .unwrap();
}
