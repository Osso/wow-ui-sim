//! Active group-loot roll durations.
use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    // Forever LootDocumentation.lua:11–23.
    let ns = ensure_namespace(state, "C_Loot")?;
    table_set_rust_fn_static(state, ns, "GetLootRollDuration", roll_duration)
}

fn roll_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    // INFERRED: refresh keeps the original timer maximum, not its current value.
    let duration = borrow_state(state)?
        .world
        .loot_rolls
        .get(&id)
        .map(|roll| roll.roll_time);
    state.push(duration.map_or(Val::Nil, Val::Num));
    Ok(1)
}
