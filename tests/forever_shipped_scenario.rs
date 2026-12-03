#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn shipped_forever_character_shows_westfall_quests_and_classic_equipment() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events(&env);
    env.exec(SCENARIO_PANELS).unwrap();
}

const SCENARIO_PANELS: &str = r#"
    ToggleWorldMap()
    assert(WorldMapFrame:IsVisible())
    assert(WorldMapFrame:GetMapID() == 1436, 'shipped map must be Westfall')
    assert(C_Map.GetBestMapForUnit('player') == 1436)
    for _, map in ipairs({1415,1436}) do
        WorldMapFrame:SetMapID(map)
        assert(WorldMapFrame:GetMapID() == map and C_Map.MapHasArt(map), 'map/parent art projection')
    end
    assert(GetRealZoneText() == 'Westfall')
    assert(UnitLevel('player') == 20)
    local displayed = {}
    for title in QuestScrollFrame.titleFramePool:EnumerateActive() do
        if title:IsShown() then displayed[title.questID] = title.Text:GetText() end
    end
    assert(displayed[12] and displayed[12]:find("The People's Militia", 1, true))
    assert(displayed[9] and displayed[9]:find('The Killing Fields', 1, true))
    assert(not displayed[80000] and not displayed[80001])
    HideUIPanel(WorldMapFrame)
    ToggleCharacter('PaperDollFrame', true)
    assert(CharacterFrame:IsVisible())
    assert(GetInventoryItemID('player', CharacterChestSlot:GetID()) == 2866)
    assert(GetInventoryItemID('player', CharacterLegsSlot:GetID()) == 2865)
    assert(CharacterChestSlot.icon:GetTexture() and CharacterLegsSlot.icon:GetTexture())
"#;

#[test]
fn original_map_area_label_displays_two_explored_areas() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events(&env);
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_SharedMapDataProviders'))
        assert(C_AddOns.IsAddOnLoaded('Blizzard_FrameXMLUtil'))
        local label = CreateFrame('Frame', nil, UIParent, 'AreaLabelFrameTemplate')
        local x, y
        local pointer = {
            IsCanvasMouseFocus = function() return true end,
            GetMapID = function() return 1436 end,
            GetNormalizedCursorPosition = function() return x, y end,
        }
        label.dataProvider = { GetMap = function() return pointer end }
        x, y = 382.5/1002, 350/668
        label:OnUpdate()
        assert(label.Name:GetText() == 'Alexston Farmstead', tostring(label.Name:GetText()))
        x, y = 635/1002, 485/668
        label:OnUpdate()
        assert(label.Name:GetText() == 'The Dust Plains', tostring(label.Name:GetText()))
        A_Admin.SetMapAreaName(922, 'Dust Plains observed name')
        label:OnUpdate()
        assert(label.Name:GetText() == 'Dust Plains observed name')
    "#).unwrap();
}
