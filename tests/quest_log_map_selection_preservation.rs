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
                WorldMapFrame:SetMapID(mapID)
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
            assert(text ~= title.ButtonText, 'quest title replaced by ButtonText')
            assert(text:GetNumPoints() == 3, value)
            local point, relative, relativePoint, x, y = text:GetPoint(1)
            assert(point == 'TOPLEFT' and x == 31 and y == -8, value)
            local point2, _, _, x2, y2 = text:GetPoint(2)
            assert(point2 == 'TOP' and x2 == 0 and y2 == -8, value)
            local point3, relative3, relativePoint3, x3 = text:GetPoint(3)
            assert(point3 == 'RIGHT' and relative3 == title.StorylineTexture and relativePoint3 == 'LEFT' and x3 == -4, value)
            assert(text:GetWidth() > 200, value)
            seen[title.questID] = true
        end
        assert(seen[80000] and seen[80001], 'expected the two supplied quest titles')
    "#).expect("original quest title anchors");
}

#[cfg(feature = "client-retail")]
#[test]
fn original_quest_scroll_range_uses_anchor_resolved_viewport() {
    let env = game_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_WorldMap'))
        OpenQuestLog()
        QuestScrollFrame:UpdateScrollChildRect()
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local s = QuestScrollFrame
        assert(s.Contents:GetHeight() < s:GetHeight())
        assert(s:GetVerticalScrollRange() == 0, s:GetVerticalScrollRange())
        s:SetVerticalScroll(s:GetVerticalScrollRange())
        assert(s:GetVerticalScroll() == 0)
        s:SetPoint('BOTTOMRIGHT', s:GetParent(), 'TOPRIGHT', 0, -90)
        s:UpdateScrollChildRect()
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local s = QuestScrollFrame
        local range = s:GetVerticalScrollRange()
        assert(s.Contents:GetHeight() > s:GetHeight())
        assert(range > 0 and range < s.Contents:GetHeight(), range)
        s:SetVerticalScroll(range)
        assert(s:GetVerticalScroll() == range)
    "#,
    )
    .unwrap();
}
