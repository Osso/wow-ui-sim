//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

#[cfg(feature = "optional-tests")]
use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn removed_item_globals_are_absent_after_game_startup(env: &WowLuaEnv) {
    env.exec(r#"
        for _, name in ipairs({
            'SplitContainerItem', 'GetItemClassInfo', 'GetItemInfo', 'GetItemQualityColor',
            'IsConsumableItem', 'IsEquippableItem', 'IsItemInRange', 'UseItemByName', 'CloseSocketInfo',
        }) do
            assert(rawget(_G, name) == nil, name .. ' raw global is present')
            assert(_G[name] == nil, name .. ' global lookup is present')
        end
    "#).unwrap();
}
}

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn patch_10_2_6_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("10.2.6"),
        known_gaps: include_str!("data/patch_10_2_6_sweep_known_gaps.json"),
        row_count: 220,
        register_env: "P1026_SWEEP_REGISTER",
        out_env: "P1026_SWEEP_OUT",
        later_registers: sweep_registers::after("10.2.6"),
    });
}
}
