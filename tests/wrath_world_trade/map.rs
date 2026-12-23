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
