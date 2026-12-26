//! Action counts over explicit slot inputs and existing charges.
//! Selection, formatter domains and empty/zero privacy policies are inferred.

use super::action_slot::{self, read_action_slot};
use super::charge_state::{cooldowns_are_restricted, read_charge_state};
use super::helpers::parse_replacement;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::stack_val;
use rilua::table_security::{unwrap_secret, wrap_host_secret_number, wrap_host_secret_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const DISPLAY_API: &str = "C_ActionBar.GetActionDisplayCount";
const USE_API: &str = "C_ActionBar.GetActionUseCount";

pub(crate) fn get_action_use_count(state: &mut LuaState) -> LuaResult<u32> {
    authenticate_argument(state, USE_API, 1)?;
    let Some(slot) = read_action_slot(state, &action_slot::USE_COUNT)? else {
        return Ok(0);
    };
    let (quantity, _, restricted) = read_count_snapshot(state, slot)?;
    let number = f64::from(quantity.unwrap_or(0));
    let result = if restricted {
        wrap_host_secret_number(state, number)
    } else {
        Val::Num(number)
    };
    state.push(result);
    Ok(1)
}

pub(crate) fn get_action_display_count(state: &mut LuaState) -> LuaResult<u32> {
    // Authenticate all original stack roots before parsing or copying strings.
    authenticate_argument(state, DISPLAY_API, 1)?;
    let maximum_value = authenticate_argument(state, DISPLAY_API, 2)?;
    let replacement_value = authenticate_argument(state, DISPLAY_API, 3)?;
    let slot = read_action_slot(state, &action_slot::DISPLAY_COUNT)?;
    let maximum = parse_maximum(maximum_value, DISPLAY_API)?;
    let replacement = parse_replacement(state, replacement_value, DISPLAY_API)?;
    // VERIFIED (answer 224): the client reads all arguments before it checks the slot range.
    let Some(slot) = slot else {
        return Ok(0);
    };
    let (_, quantity, restricted) = read_count_snapshot(state, slot)?;
    let display = format_display_count(quantity, maximum, &replacement);
    let result = if restricted {
        wrap_host_secret_string(state, &display)
    } else {
        create_string(state, &display)
    };
    state.push(result);
    Ok(1)
}

fn authenticate_argument(state: &LuaState, api: &str, position: i32) -> LuaResult<Val> {
    unwrap_secret(state, stack_val(state, position)).map_err(|_| {
        runtime_error(format!(
            "{api}: argument {position} requires an untainted caller"
        ))
    })
}

pub(crate) fn parse_maximum(value: Val, api: &str) -> LuaResult<f64> {
    match value {
        Val::Nil => Ok(9999.0),
        Val::Num(number) if number.is_finite() => Ok(number),
        _ => Err(runtime_error(format!(
            "{api}: argument 2 requires a finite number or nil"
        ))),
    }
}

fn matching_use_quantity(sim: &SimState, slot: u32, spell_id: Option<u32>) -> Option<u32> {
    let spell_id = spell_id?;
    sim.action_use_counts
        .get(&slot)
        .filter(|input| input.spell_id == spell_id)
        .map(|input| input.count)
}

fn read_count_snapshot(state: &LuaState, slot: u32) -> LuaResult<(Option<u32>, Option<u32>, bool)> {
    // One immutable borrow; no pruning or VM allocations while it is held.
    let sim = borrow_state(state)?;
    let spell_id = sim.action_bars.get(&slot).copied();
    let use_quantity = matching_use_quantity(&sim, slot, spell_id);
    let display_quantity = if spell_id.is_none() {
        ordinary_item_display_quantity(&sim, slot)
    } else {
        read_charge_state(&sim, spell_id)
            .and_then(|charge| charge.displayed_count())
            .or(use_quantity)
    };
    Ok((
        use_quantity,
        display_quantity,
        cooldowns_are_restricted(&sim),
    ))
}

// INFERRED (R88h262): display the positive quantity in ordinary carried bags.
// The native zero, reagent-bank and use-count contracts remain unknown.
fn ordinary_item_display_quantity(sim: &SimState, slot: u32) -> Option<u32> {
    use crate::client_profile::ACTIVE;
    use crate::lua_api::state_types::CollectionAction;
    if !ACTIVE.uses_retail_model() {
        return None;
    }
    let Some(CollectionAction::Item(id)) = sim.action_collections.get(&slot) else {
        return None;
    };
    let item = sim.item_info(*id)?;
    if item.stackable <= 1 {
        return None;
    }
    let count = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| {
            (0..=4).contains(bag) && item.item_id == *id && item.stack_count > 0
        })
        .map(|(_, item)| item.stack_count as u32)
        .fold(0, u32::saturating_add);
    (count > 0).then_some(count)
}

pub(crate) fn format_display_count(
    quantity: Option<u32>,
    maximum: f64,
    replacement: &str,
) -> String {
    let Some(quantity) = quantity else {
        return String::new();
    };
    if f64::from(quantity) > maximum {
        return replacement.to_owned();
    }
    quantity.to_string()
}
