//! A staggered line of the original combat text moves by `fastrandom` (`CombatText.lua:409`).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_staggered_line_starts_inside_the_range(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_CombatText'))
        CombatText:AddMessage('5', CombatTextUtil.StandardScroll, 1, 1, 1, nil, true)
        local lines = 0
        for _, line in CombatText:EnumerateActiveFontStrings() do
            lines = lines + 1
            local offset = line.startX - CombatText.textLocations.startX
            assert(math.abs(offset) <= CombatTextConstants.StaggerRange / 2, offset)
        end
        assert(lines == 1, lines)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn a_staggered_combat_text_line_starts_inside_the_stagger_range(env: &WowLuaEnv) {
    super::assert_staggered_line_starts_inside_the_range(env);
}
}

#[cfg(ptr_forever_api)]
#[path = "common/prefork_full_ui_preload.rs"]
mod stock_preload;

/// The panel addons alone give the new line no rectangle on these clients.
#[cfg(ptr_forever_api)]
#[test]
fn a_staggered_combat_text_line_starts_inside_the_stagger_range() {
    assert_staggered_line_starts_inside_the_range(&stock_preload::load_full_game_ui().unwrap());
}

/// The other clients build no prefork cases.
#[cfg(not(modern_retail_api))]
#[test]
fn a_staggered_combat_text_line_starts_inside_the_stagger_range() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_CombatText"],
        &[],
        |env, _| assert_staggered_line_starts_inside_the_range(env),
    );
}
