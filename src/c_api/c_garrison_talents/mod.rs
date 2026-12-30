//! Retail 70783 and Forever 70707 GarrisonInfoDocumentation.lua:313–327,360–374.
//! See docs/specs/garrison-talent-reads.md for R88h152 evidence and limits.
#[cfg(feature = "retail-12-1-5")]
mod completion;
mod covenant_progress;
mod marshal;
mod model;
mod research;

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::Deserialize;
use std::collections::HashMap;

#[cfg(feature = "client-wowforever")]
pub(crate) use model::Catalog;
pub(crate) use model::ProgressSnapshot;
use model::{TalentProgress, TalentView, Tree};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_Garrison")?;
    table_set_rust_fn_static(state, namespace, "GetTalentTreeInfo", read_tree)?;
    table_set_rust_fn_static(state, namespace, "GetTalentInfo", read_talent)?;
    table_set_rust_fn_static(state, namespace, "IsTalentConditionMet", read_condition)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetGarrisonTalentTreeCurrencyTypes",
        read_currency,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetGarrisonTalentTreeType",
        read_tree_type,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "ResearchTalent",
        research::research_talent,
    )?;
    #[cfg(feature = "retail-12-1-5")]
    completion::register(state, namespace)?;
    covenant_progress::register(state)?;
    Ok(())
}

fn read_currency(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let currency = {
        let sim = borrow_state(state)?;
        catalog(&sim)
            .tree(id)
            .and_then(|(row, _)| row.currency_id)
            .filter(|&currency| currency != 0)
    };
    state.push(currency.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

fn read_tree_type(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: Sanctum may have no current tree; that is not a numeric miss.
    let Some(id) = Option::<i64>::from_stack(state, 1)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let tree_type = {
        let sim = borrow_state(state)?;
        catalog(&sim).tree(id).map_or(0, |(row, _)| row.tree_type)
    };
    state.push(Val::Num(tree_type as f64));
    Ok(1)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetGarrisonTalentCatalog", supply_catalog)?;
    builder
        .set_function("SetCurrentGarrisonTalentTree", supply_current_tree)?
        .set_function("SetGarrisonTalentProgress", supply_progress)
}

fn supply_current_tree(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = Option::<i64>::from_stack(state, 1)?;
    borrow_state_mut(state)?.garrison_trees.current_tree_id = tree_id;
    Ok(0)
}

#[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
const TALENT_JSON: &str =
    include_str!("../../../data/db2/retail-12.1.5.70783/garrison-talent-catalog.json");
#[cfg(all(feature = "retail-12-1-5", feature = "client-ptr"))]
const TALENT_JSON: &str =
    include_str!("../../../data/db2/ptr-12.1.7.70493/garrison-talent-catalog.json");

#[cfg(feature = "retail-12-1-5")]
fn catalog(_: &SimState) -> &model::Catalog {
    static CATALOG: std::sync::LazyLock<model::Catalog> = std::sync::LazyLock::new(|| {
        let json = TALENT_JSON;
        serde_json::from_str::<model::Catalog>(json)
            .expect("invalid pinned garrison talent catalog")
            .index_members()
    });
    &CATALOG
}

#[cfg(feature = "client-wowforever")]
fn catalog(sim: &SimState) -> &Catalog {
    &sim.garrison_talents.catalog
}

#[cfg(feature = "client-wowforever")]
fn supply_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input = serde_json::from_str::<Catalog>(&json)
        .map_err(|error| runtime_error(format!("invalid garrison talent catalog: {error}")))?;
    borrow_state_mut(state)?.garrison_talents.catalog = input.index_members();
    Ok(0)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProgressInput {
    observed_at: i64,
    talents: HashMap<i64, TalentProgress>,
    #[serde(default)]
    unlock_world_quests: Option<HashMap<i64, i64>>,
}

fn supply_progress(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input: ProgressInput = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid garrison talent progress: {error}")))?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(quests) = input.unlock_world_quests {
        sim.garrison_talents.unlock_world_quests = quests;
    }
    sim.garrison_talents.progress = ProgressSnapshot {
        observed_at: input.observed_at,
        clock_elapsed: sim.clock_elapsed(),
        talents: input.talents,
    };
    Ok(0)
}

fn read_tree(state: &mut LuaState) -> LuaResult<u32> {
    // The original Sanctum refresh also calls the getter for unassigned tiles.
    // A nil argument is not an unknown numeric ID.
    if matches!(stack_val(state, 1), Val::Nil) {
        state.push(Val::Nil);
        return Ok(1);
    }
    let id = i64::from_stack(state, 1)?;
    let tree = {
        let sim = borrow_state(state)?;
        lookup_tree(&sim, id)
    };
    let (tree_id, row, talents) = tree.unwrap_or_default();
    let value = marshal::publish_tree(state, tree_id, &row, &talents)?;
    state.push(value);
    Ok(1)
}

fn lookup_tree(sim: &SimState, id: i64) -> Option<(i64, Tree, Vec<TalentView>)> {
    let (tree, ids) = catalog(sim).tree(id)?;
    let now = sim.garrison_talents.progress.now(sim.clock_elapsed());
    let talents = ids
        .iter()
        .filter_map(|&id| lookup_talent(sim, id, now))
        .collect();
    Some((id, tree.clone(), talents))
}

fn read_talent(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        let now = sim.garrison_talents.progress.now(sim.clock_elapsed());
        lookup_talent(&sim, id, now)
    };
    let row = row.unwrap_or_default();
    let value = marshal::publish_talent(state, &row)?;
    state.push(value);
    Ok(1)
}

fn lookup_talent(sim: &SimState, id: i64, now: i64) -> Option<TalentView> {
    let row = catalog(sim).talent(id)?.clone();
    let mut progress = sim
        .garrison_talents
        .progress
        .talents
        .get(&id)
        .cloned()
        .unwrap_or_default();
    progress.finish_own_research(now);
    Some(TalentView {
        id,
        row,
        progress,
        now,
    })
}

// The Sanctum's disabled-row branch queries the condition independently of availability.
fn read_condition(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let (met, reason) = {
        let sim = borrow_state(state)?;
        let row = sim.garrison_talents.progress.talents.get(&id);
        let met = row.and_then(|p| p.condition_met).unwrap_or(false);
        let reason = row.and_then(|p| p.player_condition_reason.clone());
        (met, reason)
    };
    state.push(Val::Bool(met));
    let text = reason.map_or(Val::Nil, |text| create_string(state, &text));
    state.push(text);
    Ok(2)
}
