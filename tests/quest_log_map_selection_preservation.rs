//! Exercise the visible original world map and quest POI selection together.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    env
}

#[test]
fn original_quest_map_follows_two_selected_maps() {
    game_env()
        .exec(
            r#"
            assert(C_AddOns.LoadAddOn('Blizzard_WorldMap'))
            OpenQuestLog()
            assert(WorldMapFrame:IsVisible() and QuestMapFrame:IsVisible(),
                'original world map and quest log should be visible')
            for _, mapID in ipairs({84, 23}) do
                C_Map.SetMapForQuestLog(mapID)
                assert(WorldMapFrame:GetMapID() == mapID,
                    'the original visible map should show the selected zone')
                assert(QuestMapFrame:SyncQuestSystemWithCurrentMap(),
                    'the original quest log should synchronize quest pins')
                assert(C_QuestLog.GetMapForQuestPOIs() == mapID,
                    'quest pins should use the selected zone')
            end
            "#,
        )
        .expect("original world map and quest pin selection");
}

#[cfg(feature = "client-retail")]
#[test]
fn original_quest_titles_use_the_authored_text_region() {
    let env = game_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_WorldMap'))
        OpenQuestLog()
        local seen = {}
        for title in QuestScrollFrame.titleFramePool:EnumerateActive() do
            local text = title.Text
            local value = text:GetText()
            if value == 'The Lost Expedition' or value == 'Explore the Old Quarry' or title.questID then
                assert(text ~= title.ButtonText, 'quest title replaced by ButtonText')
                assert(text:GetNumPoints() == 3, value)
                local point, relative, relativePoint, x, y = text:GetPoint(1)
                assert(point == 'TOPLEFT' and x == 31 and y == -8, value)
                assert(text:GetWidth() > 200, value)
                seen[value] = true
            end
        end
        local count = 0
        for _ in pairs(seen) do count = count + 1 end
        assert(count >= 2, 'expected two distinct active quest titles')
    "#).expect("original quest title anchors");
}
