//! Minimal `C_Tutorial` surface with per-id flag storage.

use crate::lua_api::SimState;
use crate::lua_api::globals::set_cvar_verb::set_native_cvar;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn register_tutorial_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_c_tutorial_table(state);
    table_set_rust_fn_static(
        state,
        table_ref,
        "AcknowledgeTutorial",
        acknowledge_tutorial,
    )?;
    table_set_rust_fn_static(state, table_ref, "HasSeenTutorial", has_seen_tutorial)?;
    table_set_rust_fn_static(state, table_ref, "GetTutorialStatus", get_tutorial_status)?;
    table_set_rust_fn_static(state, table_ref, "SetTutorialFlag", set_tutorial_flag)?;
    table_set_rust_fn_static(state, table_ref, "AbandonTutorialArea", noop)?;
    table_set_rust_fn_static(state, table_ref, "ReturnToTutorialArea", noop)?;
    table_set_rust_fn_static(state, table_ref, "GetCombatEventInfo", noop)?;
    Ok(())
}

fn ensure_c_tutorial_table(state: &mut LuaState) -> GcRef<Table> {
    let key = state.gc.intern_string_static(b"C_Tutorial");
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|table| table.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(table_ref)) = existing {
        return table_ref;
    }

    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), table, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    table_ref
}

fn noop(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn acknowledge_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    let tutorial_id = u32::from_stack(state, 1)?;
    flag(&mut *borrow_state_mut(state)?, tutorial_id);
    Ok(0)
}

/// VERIFIED (answers 253 and 255): a flagged tutorial is also a triggered one, and a new one
/// goes to the end of the ordered list.
pub(crate) fn flag(sim: &mut SimState, tutorial_id: u32) {
    if sim.tutorial_flags.insert(tutorial_id) {
        sim.seen_tutorial_order.push(tutorial_id);
    }
    sim.triggered_tutorials.insert(tutorial_id);
}

// INFERRED, R88fh (native evidence pending): use showTutorials for its stored setting.
pub(crate) fn tutorials_enabled(sim: &SimState) -> bool {
    sim.cvars
        .cached_integer_nonzero("showTutorials")
        .unwrap_or(true)
}

pub fn get_tutorials_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = tutorials_enabled(&*borrow_state(state)?);
    state.push(Val::Bool(enabled));
    Ok(1)
}

/// VERIFIED: 61 for Mists (answer 253) and 65 for Retail and Forever (R88fh).
/// INFERRED: 61 for Era and Anniversary, 65 for PTR and Wrath.
pub(crate) const LAST_TUTORIAL_ID: u32 = if cfg!(classic_client_api) { 61 } else { 65 };

pub(crate) const TRIGGER_USAGE: &str = "Usage: Trigger(\"tutorial\")";

/// VERIFIED for Mists only; the text of the other clients is not known.
const FLAG_USAGE: &str = if cfg!(feature = "client-mists") {
    "Usage: FlagTutorial(\"tutorial\")"
} else {
    TRIGGER_USAGE
};

// R88fh, answer 253, VERIFIED: a valid ID reads one bit; other IDs return no values.
pub fn is_tutorial_flagged(state: &mut LuaState) -> LuaResult<u32> {
    let Some(tutorial_id) = tutorial_id(state, TRIGGER_USAGE)? else {
        return Ok(0);
    };
    let flagged = borrow_state(state)?.tutorial_flags.contains(&tutorial_id);
    state.push(Val::Bool(flagged));
    Ok(1)
}

// R88fh, answer 253, VERIFIED: a valid ID sets its tutorial bit and returns no values.
pub fn flag_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(tutorial_id) = tutorial_id(state, FLAG_USAGE)? {
        flag(&mut *borrow_state_mut(state)?, tutorial_id);
    }
    Ok(0)
}

/// VERIFIED for Mists (answer 253); a client without one of them skips it.
const TUTORIAL_CVARS: [&str; 5] = [
    "lastVoidStorageTutorial",
    "lastGarrisonMissionTutorial",
    "shipyardMissionTutorialFirst",
    "shipyardMissionTutorialBlockade",
    "shipyardMissionTutorialAreaBuff",
];

/// VERIFIED for Mists (answer 253): clears every flag, resets the tutorial CVars and does not
/// touch `showTutorials`.
pub fn reset_tutorials(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.tutorial_flags.clear();
        sim.seen_tutorial_order.clear();
        sim.triggered_tutorials.clear();
    }
    for name in TUTORIAL_CVARS {
        let changed_default = {
            let cvars = &borrow_state(state)?.cvars;
            cvars
                .get_default(name)
                .filter(|default| cvars.get(name).as_ref() != Some(default))
        };
        if let Some(default) = changed_default {
            set_native_cvar(state, name, &default)?;
        }
    }
    Ok(0)
}

/// VERIFIED for Mists (answers 253 and 255), INFERRED for the other clients: marks every tutorial as seen, but does not add it
/// to the ordered list, and writes no CVar.
#[cfg(not(feature = "client-wrath"))]
pub fn clear_tutorials(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.tutorial_flags.extend(1..=LAST_TUTORIAL_ID);
    sim.triggered_tutorials.extend(1..=LAST_TUTORIAL_ID);
    Ok(0)
}

/// VERIFIED for Mists (answer 253), INFERRED for the other clients: true after a tutorial was
/// triggered. The native restriction (INFERRED: kiosk mode) is not modeled.
pub fn can_reset_tutorials(state: &mut LuaState) -> LuaResult<u32> {
    let seen = !borrow_state(state)?.triggered_tutorials.is_empty();
    state.push(Val::Bool(seen));
    Ok(1)
}

pub(crate) fn tutorial_id(state: &mut LuaState, usage: &str) -> LuaResult<Option<u32>> {
    let Val::Num(value) = stack_val(state, 1) else {
        return Err(plain_usage_error(state, usage));
    };
    let value = value.trunc();
    if !(1.0..=f64::from(LAST_TUTORIAL_ID)).contains(&value) {
        return Ok(None);
    }
    Ok(Some(value as u32))
}

pub(crate) fn set_tutorial_flag(state: &mut LuaState) -> LuaResult<u32> {
    let Some(tutorial_id) = tutorial_id(state, TRIGGER_USAGE)? else {
        return Ok(0);
    };
    let flagged = Option::<bool>::from_stack(state, 2)?.unwrap_or(true);
    let mut sim = borrow_state_mut(state)?;
    if flagged {
        flag(&mut sim, tutorial_id);
    } else {
        sim.tutorial_flags.remove(&tutorial_id);
        sim.seen_tutorial_order.retain(|id| *id != tutorial_id);
        sim.triggered_tutorials.remove(&tutorial_id);
    }
    Ok(0)
}

fn has_seen_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    push_seen_status(state)
}

fn get_tutorial_status(state: &mut LuaState) -> LuaResult<u32> {
    push_seen_status(state)
}

fn push_seen_status(state: &mut LuaState) -> LuaResult<u32> {
    let tutorial_id = u32::from_stack(state, 1)?;
    let seen = {
        let sim = borrow_state(state)?;
        has_tutorial_flag(&sim, tutorial_id)
    };
    state.push(Val::Bool(seen));
    Ok(1)
}

fn has_tutorial_flag(sim: &SimState, tutorial_id: u32) -> bool {
    sim.tutorial_flags.contains(&tutorial_id)
}
