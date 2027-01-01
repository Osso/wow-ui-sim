//! Supplied interaction and activity catalog records.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, project, read_input,
    register_methods, set_table_array,
};
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_base::c_api::scenario_observations::interaction_catalog::InteractionCatalog;

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let mut catalog: InteractionCatalog = read_input(state)?;
    let dungeons = std::mem::take(&mut catalog.dungeons);
    let mut sim = borrow_state_mut(state)?;
    sim.lfg_dungeon_catalog.dungeons = dungeons;
    sim.scenario_observations.interaction_catalog = catalog;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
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
