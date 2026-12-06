//! INFERRED: exact supplied profession-operation snapshots, keyed by the allocation context.
use std::collections::HashMap;

use super::{array_entry, read_field, rooted_table, text};
use crate::c_api::crafting_input::{read_allocations, read_array};
use crate::c_api::crafting_reagents::CraftingReagentInfo;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_set, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

// TradeSkillUITypesDocumentation.lua:170,349 (Retail/PTR/Forever).
const CRAFT_FIELDS: &[&str] = &[
    "recipeID",
    "baseDifficulty",
    "bonusDifficulty",
    "baseSkill",
    "bonusSkill",
    "quality",
    "craftingQuality",
    "craftingQualityID",
    "craftingDataID",
    "lowerSkillThreshold",
    "upperSkillTreshold",
    "guaranteedCraftingQualityID",
    "concentrationCurrencyID",
    "concentrationCost",
    "ingenuityRefund",
];
const GATHER_FIELDS: &[&str] = &["spellID", "maxDifficulty", "baseSkill", "bonusSkill"];
const BONUS_FIELDS: &[&str] = &["bonusStatValue", "ratingPct", "bonusRatingPct"];

type Numbers = Vec<(&'static str, f64)>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Context {
    Item(Option<String>),
    Order(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CraftKey {
    recipe: i32,
    allocations: Vec<CraftingReagentInfo>,
    context: Context,
    concentration: bool,
}

#[derive(Debug, Clone)]
struct BonusStat {
    name: String,
    description: String,
    numbers: Numbers,
}

#[derive(Debug, Clone)]
struct Operation {
    numbers: Numbers,
    quality_craft: Option<bool>,
    bonuses: Vec<BonusStat>,
}

#[derive(Debug, Clone, Default)]
pub struct OperationInputs {
    crafting: HashMap<CraftKey, Operation>,
    gathering: HashMap<i32, Operation>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = crate::c_api::ensure_namespace(state, "C_TradeSkillUI")?;
    table_set_rust_fn_static(state, ns, "GetCraftingOperationInfo", crafting)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetCraftingOperationInfoForOrder",
        crafting_order,
    )?;
    table_set_rust_fn_static(state, ns, "GetGatheringOperationInfo", gathering)
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("SetCraftingOperationInfo", set_crafting)?
        .set_function("SetCraftingOrderOperationInfo", set_order)?
        .set_function("SetGatheringOperationInfo", set_gathering)
}

fn read_key(state: &mut LuaState, order: bool) -> LuaResult<CraftKey> {
    let recipe = i32::from_stack(state, 1)?;
    let allocations = read_allocations(state, stack_val(state, 2))?;
    let context = if order {
        Context::Order(String::from_stack(state, 3)?)
    } else {
        Context::Item(Option::<String>::from_stack(state, 3)?)
    };
    Ok(CraftKey {
        recipe,
        allocations,
        context,
        concentration: bool::from_stack(state, 4)?,
    })
}

fn crafting(state: &mut LuaState) -> LuaResult<u32> {
    read_crafting(state, false)
}

fn crafting_order(state: &mut LuaState) -> LuaResult<u32> {
    read_crafting(state, true)
}

fn read_crafting(state: &mut LuaState, order: bool) -> LuaResult<u32> {
    let key = read_key(state, order)?;
    let result = borrow_state(state)?
        .crafting
        .operations
        .crafting
        .get(&key)
        .cloned();
    push_operation(state, result)
}

fn gathering(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let result = borrow_state(state)?
        .crafting
        .operations
        .gathering
        .get(&recipe)
        .cloned();
    push_operation(state, result)
}

fn set_crafting(state: &mut LuaState) -> LuaResult<u32> {
    set_crafting_input(state, false)
}

fn set_order(state: &mut LuaState) -> LuaResult<u32> {
    set_crafting_input(state, true)
}

fn set_crafting_input(state: &mut LuaState, order: bool) -> LuaResult<u32> {
    let key = read_key(state, order)?;
    let value = stack_val(state, 5);
    let record = read_operation(state, value, true)?;
    if record.as_ref().is_some_and(|row| {
        row.numbers
            .iter()
            .any(|&(name, id)| name == "recipeID" && id != f64::from(key.recipe))
    }) {
        return Err(runtime_error("operation recipeID does not match request"));
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(record) = record {
        sim.crafting.operations.crafting.insert(key, record);
    } else {
        sim.crafting.operations.crafting.remove(&key);
    }
    Ok(0)
}

fn set_gathering(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let record = read_operation(state, stack_val(state, 2), false)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(record) = record {
        sim.crafting.operations.gathering.insert(recipe, record);
    } else {
        sim.crafting.operations.gathering.remove(&recipe);
    }
    Ok(0)
}

fn read_numbers(state: &mut LuaState, table: Val, keys: &[&'static str]) -> LuaResult<Numbers> {
    keys.iter()
        .map(|&key| match read_field(state, table, key)? {
            Val::Num(n) if n.is_finite() => Ok((key, n)),
            _ => Err(runtime_error(format!("missing or invalid {key}"))),
        })
        .collect()
}

fn read_text(state: &mut LuaState, table: Val, key: &str) -> LuaResult<String> {
    let value = read_field(state, table, key)?;
    if !matches!(value, Val::Str(_)) {
        return Err(runtime_error(format!("missing or invalid {key}")));
    }
    val_to_string(state, value).ok_or_else(|| runtime_error(format!("invalid {key}")))
}

fn read_bonus(state: &mut LuaState, row: Val) -> LuaResult<BonusStat> {
    Ok(BonusStat {
        name: read_text(state, row, "bonusStatName")?,
        description: read_text(state, row, "ratingDescription")?,
        numbers: read_numbers(state, row, BONUS_FIELDS)?,
    })
}

fn read_quality_craft(state: &mut LuaState, table: Val, craft: bool) -> LuaResult<Option<bool>> {
    if !craft {
        return Ok(None);
    }
    match read_field(state, table, "isQualityCraft")? {
        Val::Bool(value) => Ok(Some(value)),
        _ => Err(runtime_error("isQualityCraft must be boolean")),
    }
}

fn read_operation(state: &mut LuaState, table: Val, craft: bool) -> LuaResult<Option<Operation>> {
    if table.is_nil() {
        return Ok(None);
    }
    let keys = if craft { CRAFT_FIELDS } else { GATHER_FIELDS };
    let numbers = read_numbers(state, table, keys)?;
    let quality_craft = read_quality_craft(state, table, craft)?;
    let bonuses = read_field(state, table, "bonusStats")?;
    let bonuses = read_array(state, bonuses)?
        .into_iter()
        .map(|row| read_bonus(state, row))
        .collect::<LuaResult<_>>()?;
    Ok(Some(Operation {
        numbers,
        quality_craft,
        bonuses,
    }))
}

fn write_numbers(state: &mut LuaState, table: Val, numbers: &Numbers) {
    for &(key, value) in numbers {
        table_set(state, table, key, Val::Num(value));
    }
}

fn push_bonuses(state: &mut LuaState, bonuses: &[BonusStat]) -> Val {
    let array = rooted_table(state);
    for (index, bonus) in bonuses.iter().enumerate() {
        let row = rooted_table(state);
        text(state, row, "bonusStatName", &bonus.name);
        text(state, row, "ratingDescription", &bonus.description);
        write_numbers(state, row, &bonus.numbers);
        array_entry(state, array, index, row);
    }
    array
}

fn push_operation(state: &mut LuaState, operation: Option<Operation>) -> LuaResult<u32> {
    let Some(operation) = operation else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = rooted_table(state);
    write_numbers(state, table, &operation.numbers);
    if let Some(quality) = operation.quality_craft {
        table_set(state, table, "isQualityCraft", Val::Bool(quality));
    }
    let bonuses = push_bonuses(state, &operation.bonuses);
    table_set(state, table, "bonusStats", bonuses);
    state.push(table);
    Ok(1)
}
