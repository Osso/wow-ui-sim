//! A staggered line of the original combat text moves by `fastrandom` (`CombatText.lua:409`).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn a_staggered_combat_text_line_starts_inside_the_stagger_range(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_CombatText'))
        CombatText:AddMessage('5', CombatTextUtil.StandardScroll, 1, 1, 1, nil, true)
        local lines = 0
        for _, line in CombatText:EnumerateActiveFontStrings() do
            lines = lines + 1
            local offset = line.startX - CombatText.textLocations.startX
            assert(math.abs(offset) <= CombatTextConstants.StaggerRange / 2, offset)
        end
        assert(lines == 1, lines)
    "#).unwrap();
}
}
