//! Availability of the Trading Post, the Traveler's Log and the tutorials tab for `C_PlayerInfo`.
//! See `docs/specs/encounter-journal-availability.md`.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use sim_base::spell_description_resolver::conditions::has_aura;

/// PlayerCondition 106228 of Retail and PTR: one of the two Trading Post introductions, or the aura.
const INTRODUCTION_QUESTS: [i32; 2] = [66858, 66959];
const TRAVELERS_LOG_AURA: u32 = 424_143;

const QUERIES: &[(&str, RustFn)] = &[
    ("IsTravelersLogAvailable", is_travelers_log_available),
    ("IsTradingPostAvailable", is_trading_post_available),
    ("IsTutorialsTabAvailable", is_tutorials_tab_available),
];

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PlayerInfo")?;
    for &(name, query) in QUERIES {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    Ok(())
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetTravelersLogAvailable", set_travelers_log_available)?
        .set_function("SetTradingPostAvailable", set_trading_post_available)?
        .set_function("SetTutorialsTabAvailable", set_tutorials_tab_available)
}

fn push_answer(state: &mut LuaState, read: fn(&SimState) -> bool) -> LuaResult<u32> {
    let available = read(&*borrow_state(state)?);
    state.push(Val::Bool(available));
    Ok(1)
}

/// Forever has no condition, so each player has the Traveler's Log.
fn has_travelers_log(sim: &SimState) -> bool {
    let completed = &sim.quest_log_entries.completed_quest_ids;
    sim.player.present
        && (cfg!(feature = "client-wowforever")
            || INTRODUCTION_QUESTS
                .iter()
                .any(|quest| completed.contains(quest))
            || has_aura(sim, TRAVELERS_LOG_AURA))
}

fn is_travelers_log_available(state: &mut LuaState) -> LuaResult<u32> {
    push_answer(state, |sim| {
        let supplied = sim.player.travelers_log_available;
        supplied.unwrap_or_else(|| has_travelers_log(sim))
    })
}

fn is_trading_post_available(state: &mut LuaState) -> LuaResult<u32> {
    push_answer(state, |sim| sim.forever_startup.trading_post_available)
}

fn is_tutorials_tab_available(state: &mut LuaState) -> LuaResult<u32> {
    push_answer(state, |sim| {
        sim.player.present && sim.forever_startup.tutorials_tab_available
    })
}

fn read_answer(state: &LuaState, input: &str) -> LuaResult<bool> {
    match Val::from_stack(state, 1)? {
        Val::Bool(available) => Ok(available),
        _ => Err(runtime_error(format!(
            "A_Admin.{input}: expected a boolean"
        ))),
    }
}

fn set_travelers_log_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_answer(state, "SetTravelersLogAvailable")?;
    borrow_state_mut(state)?.player.travelers_log_available = Some(available);
    Ok(0)
}

fn set_trading_post_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_answer(state, "SetTradingPostAvailable")?;
    borrow_state_mut(state)?
        .forever_startup
        .trading_post_available = available;
    Ok(0)
}

fn set_tutorials_tab_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_answer(state, "SetTutorialsTabAvailable")?;
    borrow_state_mut(state)?
        .forever_startup
        .tutorials_tab_available = available;
    Ok(0)
}
