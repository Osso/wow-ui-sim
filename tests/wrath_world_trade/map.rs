use super::{open_env, run};

#[test]
fn world_map_shows_the_zone_and_zooms_out_and_back_in() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetZone("Elwynn Forest", 12)
        ToggleFrame(WorldMapFrame)
        assert(WorldMapFrame:IsVisible(), "world map")
        assert(WorldMapDetailTile1:GetTexture() == "Interface\\WorldMap\\Elwynn\\Elwynn1", WorldMapDetailTile1:GetTexture())
        local x, y = GetPlayerMapPosition("player")
        assert(x > 0 and y > 0, "player is not on the own zone map")
        "#,
    );
    run(
        &env,
        r#"
        WorldMapZoomOutButton:Click()
        assert(GetCurrentMapContinent() == 2 and GetCurrentMapZone() == 0)
        assert(WorldMapDetailTile1:GetTexture() == "Interface\\WorldMap\\Azeroth\\Azeroth1", WorldMapDetailTile1:GetTexture())
        ProcessMapClick(GetPlayerMapPosition("player"))
        assert(WorldMapDetailTile1:GetTexture() == "Interface\\WorldMap\\Elwynn\\Elwynn1", WorldMapDetailTile1:GetTexture())
        "#,
    );
}

#[test]
fn quest_area_gives_an_icon_on_its_zone_map() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetZone("Elwynn Forest", 12)
        SetMapToCurrentZone()
        local _, x, y = QuestPOIGetIconInfo(80001)
        assert(x > 0 and x < 1 and y > 0 and y < 1, "quest icon")
        assert(GetQuestWorldMapAreaID(80001) == GetCurrentMapAreaID() - 1)
        "#,
    );
}

#[test]
fn a_drawn_quest_area_names_its_quest_under_the_cursor() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetZone("Elwynn Forest", 12)
        ToggleFrame(WorldMapFrame)
        local _, x, y = QuestPOIGetIconInfo(80001)
        WorldMapBlobFrame:DrawQuestBlob(80001, true)
        local row, objectives = WorldMapBlobFrame:UpdateMouseOverTooltip(x, y)
        assert(select(9, GetQuestLogTitle(row)) == 80001, "quest log row")
        assert(objectives == GetNumQuestLeaderBoards(row), "objectives")
        WorldMapQuestPOI_SetTooltip(nil, row, objectives)
        assert(WorldMapTooltipTextLeft1:GetText() == GetQuestLogTitle(row), "tooltip title")
        assert(WorldMapBlobFrame:UpdateMouseOverTooltip(0, 0) == nil, "outside the area")
        WorldMapBlobFrame:DrawQuestBlob(80001, false)
        assert(WorldMapBlobFrame:UpdateMouseOverTooltip(x, y) == nil, "removed area")
        "#,
    );
}
