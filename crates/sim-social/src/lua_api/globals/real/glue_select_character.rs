//! Existing R45 SelectCharacter producer; behavior-neutral factoring.
//! Existing profile publication and numeric grammar/overflow limits are unchanged.
use crate::c_api::c_login::character_roster::slots_for_sim;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "SelectCharacter", select_character)
}

fn read_selection_index(state: &LuaState) -> LuaResult<f64> {
    let value = stack_val(state, 1);
    let number = match value {
        Val::Num(number) => Some(number),
        // Convertible strings are INFERRED; the full native grammar is UNKNOWN.
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.trim().parse::<f64>().ok()),
        _ => None,
    }
    .ok_or_else(|| plain_usage_error(state, "Usage: SelectCharacter(index)"))?;
    let truncated = number.trunc();
    // Defensive simulator coverage boundary, NOT a native conversion contract.
    // R45 leaves non-finite and conversion-overflow behavior UNKNOWN. Do not let
    // a saturating Rust cast accidentally define either native behavior.
    if !truncated.is_finite() || truncated < f64::from(i32::MIN) || truncated > f64::from(i32::MAX)
    {
        return Err(runtime_error(
            "SelectCharacter: numeric conversion outside simulator coverage (native behavior unknown)",
        ));
    }
    Ok(truncated)
}

fn resolved_selection_slot(state: &LuaState, truncated: f64) -> LuaResult<Option<usize>> {
    let slots = {
        let sim = borrow_state(state)?;
        slots_for_sim(&sim)
    };
    if slots.is_empty() {
        return Ok(None);
    }
    let index = if truncated >= 1.0 && truncated <= slots.len() as f64 {
        (truncated - 1.0) as usize
    } else {
        0
    };
    if slots[index].resolved_record().is_none() {
        return Ok(None);
    }
    Ok(Some(index))
}

/// The next list starts at this row (VERIFIED Retail and Forever, answer 641). `lastCharacterIndex`
/// counts in the order of `SaveCharacterOrder`, from zero.
fn keep_selected_row(sim: &mut SimState, index: usize) {
    let mut order = sim.glue_login.saved_character_order.iter();
    let row = order.position(|id| usize::try_from(*id) == Ok(index + 1));
    let row = row.unwrap_or(index).to_string();
    sim.cvars.set_temporary("lastCharacterIndex", &row);
}

fn select_character(state: &mut LuaState) -> LuaResult<u32> {
    let truncated = read_selection_index(state)?;
    let Some(index) = resolved_selection_slot(state, truncated)? else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.glue_login.selected_character_index == index as i64 {
            return Ok(0);
        }
        sim.glue_login.selected_character_index = index as i64;
        if !ACTIVE.has_classic_glue() {
            keep_selected_row(&mut sim, index);
        }
    }
    fire_named_event_state(
        state,
        "UPDATE_SELECTED_CHARACTER",
        &[Val::Num((index + 1) as f64)],
    );
    Ok(0)
}
