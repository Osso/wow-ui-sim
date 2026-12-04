#![cfg(any(feature = "client-retail", feature = "client-ptr", feature = "client-wowforever", feature = "client-mists", feature = "client-era", feature = "client-anniversary"))]

#[test]
fn min_item_level_has_no_floor_without_scaling() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec("assert(select('#', C_PaperDollInfo.GetMinItemLevel()) == 1); assert(C_PaperDollInfo.GetMinItemLevel() == nil)").unwrap();
}

#[cfg(feature = "client-retail")]
#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

#[cfg(feature = "client-retail")]
#[test]
fn original_character_stats_display_respects_scaling_floor() {
    let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
    env.exec(r#"
        A_Admin.SetItemLevel(615)
        for _, case in ipairs({{640, 640}, {580, 615}, {0, 615}, {nil, 615}}) do
            A_Admin.SetMinimumItemLevel(case[1])
            PaperDollFrame_UpdateStats()
            local actual = CharacterStatsPane.ItemLevelFrame.Value:GetText()
            assert(tonumber(actual) == case[2], 'item-level display: '..tostring(actual))
            if not case[1] or case[1] == 0 then
                assert(C_PaperDollInfo.GetMinItemLevel() == nil)
            end
        end
        A_Admin.SetMinimumItemLevel(640)
        A_Admin.SetPlayerPresent(false)
        assert(select('#', C_PaperDollInfo.GetMinItemLevel()) == 1)
        assert(C_PaperDollInfo.GetMinItemLevel() == nil)
    "#).unwrap();
}
