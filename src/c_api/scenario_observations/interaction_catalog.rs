//! Supplied interaction and activity catalog records.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, project, read_input,
    register_methods, set_table_array,
};
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct InteractionCatalog {
    dungeons: BTreeMap<u32, Dungeon>,
    gossip_widgets: BTreeMap<u32, Vec<GossipWidget>>,
    battlegrounds_by_level: BTreeMap<u32, Vec<Battleground>>,
    allowed_class_ids: BTreeSet<u32>,
    current_companion_scene: u32,
    companion_scenes: BTreeMap<u32, u32>,
    companion_locked_text: BTreeMap<u32, String>,
    current_companion_locked_text: String,
    companion_trait_trees: BTreeSet<u32>,
    current_companion_id: Option<u32>,
    companion_factions: BTreeMap<u32, u32>,
    profession_root_paths: BTreeMap<u32, u32>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Dungeon {
    name: String,
    icon_id: u32,
    link: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GossipWidget {
    widget_type: u32,
    ui_widget_set_id: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Battleground {
    id: u32,
    icon: u32,
    name: String,
    is_epic: bool,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .interaction_catalog = catalog;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever LFGInfoDocumentation.lua:144.
    register_methods(state, "C_LFGInfo", &[("GetDungeonInfo", dungeon_info)])?;
    // Retail and Forever GossipInfoDocumentation.lua:109.
    register_methods(
        state,
        "C_GossipInfo",
        &[("GetOptionUIWidgetSetsAndTypesByOptionID", gossip_widgets)],
    )?;
    // Retail and Forever PvpInfoDocumentation.lua:401.
    register_methods(
        state,
        "C_PvP",
        &[("GetLevelUpBattlegrounds", battlegrounds)],
    )?;
    register_capabilities(state)
}

fn register_capabilities(state: &mut LuaState) -> LuaResult<()> {
    // Retail GameRulesDocumentation.lua:177; Forever:195.
    register_methods(
        state,
        "C_GameRules",
        &[("IsClassAllowedForGameMode", allowed_class)],
    )?;
    // Retail and Forever DelvesUIDocumentation.lua:21,184,244.
    register_methods(
        state,
        "C_DelvesUI",
        &[
            ("GetModelSceneForCompanion", companion_scene),
            ("GetCompanionInfoForActivePlayer", current_companion),
            ("GetFactionForCompanion", companion_faction),
            ("GetLockedTextForCompanion", companion_locked_text),
            ("IsTraitTreeForCompanion", companion_trait_tree),
        ],
    )?;
    // Retail and Forever ProfessionSpecUIDocumentation.lua:166.
    register_methods(state, "C_ProfSpecs", &[("GetRootPathForTab", root_path)])
}

fn dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .scenario_observations
        .interaction_catalog
        .dungeons
        .get(&id)
        .cloned();
    let Some(row) = row else { return Ok(0) };
    let name = create_string(state, &row.name);
    let link = row
        .link
        .as_ref()
        .map_or(Val::Nil, |link| create_string(state, link));
    let table = create_table_with_fields(
        state,
        &[
            ("name", name),
            ("iconID", Val::Num(f64::from(row.icon_id))),
            ("link", link),
        ],
    );
    state.push(table);
    Ok(1)
}

fn gossip_widgets(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rows = borrow_state(state)?
        .scenario_observations
        .interaction_catalog
        .gossip_widgets
        .get(&id)
        .cloned();
    let Some(rows) = rows else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let result = create_table(state);
    for (index, row) in rows.into_iter().enumerate() {
        let table = create_table_with_fields(
            state,
            &[
                ("widgetType", Val::Num(f64::from(row.widget_type))),
                ("uiWidgetSetID", Val::Num(f64::from(row.ui_widget_set_id))),
            ],
        );
        set_table_array(state, result, index as i64 + 1, table);
    }
    state.push(result);
    Ok(1)
}

fn battlegrounds(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let rows = borrow_state(state)?
        .scenario_observations
        .interaction_catalog
        .battlegrounds_by_level
        .get(&level)
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    for (index, row) in rows.into_iter().enumerate() {
        let name = create_string(state, &row.name);
        let table = create_table_with_fields(
            state,
            &[
                ("id", Val::Num(f64::from(row.id))),
                ("icon", Val::Num(f64::from(row.icon))),
                ("name", name),
                ("isEpic", Val::Bool(row.is_epic)),
            ],
        );
        set_table_array(state, result, index as i64 + 1, table);
    }
    state.push(result);
    Ok(1)
}

fn allowed_class(state: &mut LuaState) -> LuaResult<u32> {
    let class = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.interaction_catalog.allowed_class_ids.contains(&class))
    })
}

fn companion_scene(state: &mut LuaState) -> LuaResult<u32> {
    let companion = Option::<u32>::from_stack(state, 1)?;
    project(state, |o| {
        let catalog = &o.interaction_catalog;
        let id = match companion {
            Some(id) => catalog
                .companion_scenes
                .get(&id)
                .copied()
                .unwrap_or_default(),
            None => catalog.current_companion_scene,
        };
        Val::Num(f64::from(id))
    })
}

fn root_path(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    project(state, |o| {
        o.interaction_catalog
            .profession_root_paths
            .get(&tab)
            .copied()
            .map_or(Val::Nil, |id| Val::Num(f64::from(id)))
    })
}

#[cfg(test)]
const CATALOG_CASE: &str = r#"
    A_Admin.SetInteractionCatalog('{"dungeons":{"17":{"name":"First Dungeon","iconId":134400,"link":"|Hinstance:17|h[First Dungeon]|h"},"21":{"name":"Second Dungeon","iconId":134401}},"gossipWidgets":{"6":[{"widgetType":1,"uiWidgetSetId":20},{"widgetType":2,"uiWidgetSetId":30}],"7":[{"widgetType":3,"uiWidgetSetId":40}]},"battlegroundsByLevel":{"10":[{"id":17,"icon":134400,"name":"First Ground","isEpic":false}],"20":[{"id":18,"icon":134402,"name":"Second Ground","isEpic":true}]}}')
    local a,b = C_LFGInfo.GetDungeonInfo(17), C_LFGInfo.GetDungeonInfo(21)
    assert(a.name == "First Dungeon" and a.iconID == 134400 and a.link == "|Hinstance:17|h[First Dungeon]|h")
    assert(b.name == "Second Dungeon" and b.iconID == 134401 and b.link == nil)
    local one,two = C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(6), C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(7)
    assert(#one == 2 and one[1].widgetType == 1 and one[2].uiWidgetSetID == 30)
    assert(#two == 1 and two[1].uiWidgetSetID == 40 and two[1].widgetType == 3)
    local rows,more = C_PvP.GetLevelUpBattlegrounds(10), C_PvP.GetLevelUpBattlegrounds(20)
    assert(#rows == 1 and rows[1].id == 17 and rows[1].icon == 134400 and rows[1].name == "First Ground" and not rows[1].isEpic)
    assert(#more == 1 and more[1].id == 18 and more[1].icon == 134402 and more[1].name == "Second Ground" and more[1].isEpic)
    a.name = "Modified"; one[1].uiWidgetSetID = 999; rows[1].name = "Modified"
    assert(C_LFGInfo.GetDungeonInfo(17).name == "First Dungeon")
    assert(C_GossipInfo.GetOptionUIWidgetSetsAndTypesByOptionID(6)[1].uiWidgetSetID == 20)
    assert(C_PvP.GetLevelUpBattlegrounds(10)[1].name == "First Ground")
    A_Admin.SetInteractionCatalog('{}')
    assert(select('#', C_LFGInfo.GetDungeonInfo(17)) == 0)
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

fn companion_locked_text(state: &mut LuaState) -> LuaResult<u32> {
    let companion = Option::<u32>::from_stack(state, 1)?;
    let text = {
        let sim = borrow_state(state)?;
        let catalog = &sim.scenario_observations.interaction_catalog;
        match companion {
            Some(id) => catalog
                .companion_locked_text
                .get(&id)
                .cloned()
                .unwrap_or_default(),
            None => catalog.current_companion_locked_text.clone(),
        }
    };
    let value = create_string(state, &text);
    state.push(value);
    Ok(1)
}
fn companion_trait_tree(state: &mut LuaState) -> LuaResult<u32> {
    let tree = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.interaction_catalog.companion_trait_trees.contains(&tree))
    })
}

fn current_companion(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(
            o.interaction_catalog
                .current_companion_id
                .unwrap_or_default(),
        ))
    })
}

fn companion_faction(state: &mut LuaState) -> LuaResult<u32> {
    let companion = Option::<u32>::from_stack(state, 1)?;
    project(state, |o| {
        let catalog = &o.interaction_catalog;
        let faction = companion
            .or(catalog.current_companion_id)
            .and_then(|id| catalog.companion_factions.get(&id))
            .copied()
            .unwrap_or_default();
        Val::Num(f64::from(faction))
    })
}
