#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const RIGHT_CLICK: &str = r#"
    local button = CreateFrame("Button")
    Mixin(button, GuildBankItemButtonMixin)
    button:SetID(1)
    button:OnClick("RightButton")
"#;

#[test]
fn right_click_guild_bank_withdrawal_respects_permission() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env, &ui, &["Blizzard_GuildBankUI"], &[],
    );
    prepare_bank(&env);
    env.exec(RIGHT_CLICK).unwrap();
    assert!(env.state().borrow().guild_bank_items.contains_key(&(1, 1)));
    env.state().borrow_mut().guild_bank_tabs[0].remaining_withdrawals = 1;
    env.exec(RIGHT_CLICK).unwrap();
    let sim = env.state().borrow();
    assert!(!sim.guild_bank_items.contains_key(&(1, 1)));
    assert_eq!(sim.bag_items.get(&(0, 1)).unwrap().item_id, 6948);
    assert_eq!(sim.guild_bank_tabs[0].remaining_withdrawals, 0);
}

fn prepare_bank(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.ClearBags()
        A_Admin.ClearGuildBank()
        A_Admin.ClearGuildBankTabs()
        A_Admin.AddGuildBankTab("Supplies", "", true, false, 4, 0, false)
        A_Admin.AddGuildBankItem(1, 1, 6948, 1)
        SetCurrentGuildBankTab(1)
    "#).unwrap();
}
