pub(super) use sim_combat::c_api::scenario_observations::interaction_catalog::register;
pub(super) use sim_combat::c_api::scenario_observations::interaction_catalog::supply;
/// The dungeon IDs are in no client, so an empty catalog leaves no row of the group finder.
#[cfg(test)]
const CATALOG_CASE: &str = r#"
    A_Admin.SetInteractionCatalog('{"dungeons":{"990017":{"name":"First Dungeon","iconId":134400,"link":"|Hinstance:17|h[First Dungeon]|h"},"990021":{"name":"Second Dungeon","iconId":134401}},"gossipWidgets":{"6":[{"widgetType":1,"uiWidgetSetId":20},{"widgetType":2,"uiWidgetSetId":30}],"7":[{"widgetType":3,"uiWidgetSetId":40}]},"battlegroundsByLevel":{"10":[{"id":17,"icon":134400,"name":"First Ground","isEpic":false}],"20":[{"id":18,"icon":134402,"name":"Second Ground","isEpic":true}]}}')
    local a,b = C_LFGInfo.GetDungeonInfo(990017), C_LFGInfo.GetDungeonInfo(990021)
    assert(a.name == "First Dungeon" and a.iconID == 134400 and a.link == "|Hinstance:17|h[First Dungeon]|h")
    assert(b.name == "Second Dungeon" and b.iconID == 134401 and b.link == nil)
    local one,two = C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(6), C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(7)
    assert(#one == 2 and one[1].widgetType == 1 and one[2].uiWidgetSetID == 30)
    assert(#two == 1 and two[1].uiWidgetSetID == 40 and two[1].widgetType == 3)
    local rows,more = C_PvP.GetLevelUpBattlegrounds(10), C_PvP.GetLevelUpBattlegrounds(20)
    assert(#rows == 1 and rows[1].id == 17 and rows[1].icon == 134400 and rows[1].name == "First Ground" and not rows[1].isEpic)
    assert(#more == 1 and more[1].id == 18 and more[1].icon == 134402 and more[1].name == "Second Ground" and more[1].isEpic)
    a.name = "Modified"; one[1].uiWidgetSetID = 999; rows[1].name = "Modified"
    assert(C_LFGInfo.GetDungeonInfo(990017).name == "First Dungeon")
    assert(C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(6)[1].uiWidgetSetID == 20)
    assert(C_PvP.GetLevelUpBattlegrounds(10)[1].name == "First Ground")
    A_Admin.SetInteractionCatalog('{}')
    assert(select('#', C_LFGInfo.GetDungeonInfo(990017)) == 0)
    assert(C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(6) == nil)
    assert(#C_PvP.GetLevelUpBattlegrounds(10) == 0)
"#;

#[cfg(test)]
#[test]
fn interaction_catalog_projects_independent_records() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(CATALOG_CASE)
        .unwrap();
}

#[cfg(test)]
#[test]
fn game_mode_companion_and_profession_catalogs_replace_inputs() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetInteractionCatalog('{"allowedClassIds":[1,2],"currentCompanionScene":100,"companionScenes":{"1":101,"2":102},"professionRootPaths":{"10":300,"20":400}}')
        assert(C_GameRules.IsClassAllowedForGameMode(1) and not C_GameRules.IsClassAllowedForGameMode(3))
        assert(C_DelvesUI.GetModelSceneForCompanion() == 100 and C_DelvesUI.GetModelSceneForCompanion(1) == 101 and C_DelvesUI.GetModelSceneForCompanion(2) == 102)
        assert(C_ProfSpecs.GetRootPathForTab(10) == 300 and C_ProfSpecs.GetRootPathForTab(20) == 400)
        A_Admin.SetInteractionCatalog('{"allowedClassIds":[3],"currentCompanionScene":200,"companionScenes":{"1":201},"professionRootPaths":{"10":500}}')
        assert(not C_GameRules.IsClassAllowedForGameMode(1) and C_GameRules.IsClassAllowedForGameMode(3))
        assert(C_DelvesUI.GetModelSceneForCompanion() == 200 and C_DelvesUI.GetModelSceneForCompanion(1) == 201 and C_DelvesUI.GetModelSceneForCompanion(2) == 0)
        assert(C_ProfSpecs.GetRootPathForTab(10) == 500 and C_ProfSpecs.GetRootPathForTab(20) == nil)
    "#).unwrap();
}
