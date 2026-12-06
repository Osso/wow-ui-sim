//! Host-supplied profession operation estimates, keyed by the complete request.
use crate::c_api::crafting_input::read_allocations;
use crate::c_api::crafting_reagents::CraftingReagentInfo;
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Target {
    Item(Option<String>),
    Order(String),
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Request {
    recipe: i32,
    reagents: Vec<CraftingReagentInfo>,
    target: Target,
    concentration: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct OperationInputs {
    crafting: HashMap<Request, CraftingOperation>,
    gathering: HashMap<i32, GatheringOperation>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BonusStat {
    bonus_stat_name: String,
    bonus_stat_value: f64,
    rating_description: String,
    rating_pct: f64,
    bonus_rating_pct: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CraftingOperation {
    #[serde(rename = "recipeID")]
    recipe_id: i32,
    base_difficulty: f64,
    bonus_difficulty: f64,
    base_skill: f64,
    bonus_skill: f64,
    is_quality_craft: bool,
    quality: f64,
    crafting_quality: f64,
    #[serde(rename = "craftingQualityID")]
    crafting_quality_id: i32,
    #[serde(rename = "craftingDataID")]
    crafting_data_id: i32,
    lower_skill_threshold: f64,
    upper_skill_treshold: f64,
    #[serde(rename = "guaranteedCraftingQualityID")]
    guaranteed_crafting_quality_id: i32,
    bonus_stats: Vec<BonusStat>,
    #[serde(rename = "concentrationCurrencyID")]
    concentration_currency_id: i32,
    concentration_cost: f64,
    ingenuity_refund: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GatheringOperation {
    #[serde(rename = "spellID")]
    spell_id: i32,
    max_difficulty: f64,
    base_skill: f64,
    bonus_skill: f64,
    bonus_stats: Vec<BonusStat>,
}

fn supported() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if supported() {
        let ns = super::ensure_namespace(state, "C_TradeSkillUI")?;
        for (name, handler) in [
            ("GetCraftingOperationInfo", crafting as rilua::RustFn),
            ("GetCraftingOperationInfoForOrder", order),
            ("GetGatheringOperationInfo", gathering),
        ] {
            table_set_rust_fn_static(state, ns, name, handler)?;
        }
    }
    Ok(())
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    if !supported() {
        return Ok(b);
    }
    b.set_function("SetCraftingOperationInfo", set_crafting)?
        .set_function("SetCraftingOperationInfoForOrder", set_order)?
        .set_function("SetGatheringOperationInfo", set_gathering)
}

fn request(state: &mut LuaState, for_order: bool) -> LuaResult<Request> {
    let recipe = i32::from_stack(state, 1)?;
    let reagents = read_allocations(state, stack_val(state, 2))?;
    let target = if for_order {
        Target::Order(String::from_stack(state, 3)?)
    } else {
        Target::Item(Option::<String>::from_stack(state, 3)?)
    };
    Ok(Request {
        recipe,
        reagents,
        target,
        concentration: bool::from_stack(state, 4)?,
    })
}

fn push_record<T: Serialize>(state: &mut LuaState, record: Option<T>) -> LuaResult<u32> {
    let value = serde_json::to_value(record).map_err(|e| runtime_error(e.to_string()))?;
    let value = allocate_lua_value_from_json(state, &value);
    state.push(value);
    Ok(1)
}

fn crafting(state: &mut LuaState) -> LuaResult<u32> {
    get_operation(state, false)
}
fn order(state: &mut LuaState) -> LuaResult<u32> {
    get_operation(state, true)
}
fn get_operation(state: &mut LuaState, for_order: bool) -> LuaResult<u32> {
    let key = request(state, for_order)?;
    let record = borrow_state(state)?
        .crafting
        .operations
        .crafting
        .get(&key)
        .cloned();
    push_record(state, record)
}
fn gathering(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let record = borrow_state(state)?
        .crafting
        .operations
        .gathering
        .get(&id)
        .cloned();
    push_record(state, record)
}

fn set_crafting(state: &mut LuaState) -> LuaResult<u32> {
    set_operation(state, false)
}
fn set_order(state: &mut LuaState) -> LuaResult<u32> {
    set_operation(state, true)
}
fn set_operation(state: &mut LuaState, for_order: bool) -> LuaResult<u32> {
    let key = request(state, for_order)?;
    let input = Option::<String>::from_stack(state, 5)?;
    let record: Option<CraftingOperation> = input
        .map(|s| serde_json::from_str(&s))
        .transpose()
        .map_err(|e| runtime_error(e.to_string()))?;
    if record.as_ref().is_some_and(|r| r.recipe_id != key.recipe) {
        return Err(runtime_error("operation recipeID does not match request"));
    }
    let mut sim = borrow_state_mut(state)?;
    let records = &mut sim.crafting.operations.crafting;
    if let Some(record) = record {
        records.insert(key, record);
    } else {
        records.remove(&key);
    }
    Ok(0)
}
fn set_gathering(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let input = Option::<String>::from_stack(state, 2)?;
    let record: Option<GatheringOperation> = input
        .map(|s| serde_json::from_str(&s))
        .transpose()
        .map_err(|e| runtime_error(e.to_string()))?;
    let mut sim = borrow_state_mut(state)?;
    let records = &mut sim.crafting.operations.gathering;
    if let Some(record) = record {
        records.insert(id, record);
    } else {
        records.remove(&id);
    }
    Ok(0)
}
