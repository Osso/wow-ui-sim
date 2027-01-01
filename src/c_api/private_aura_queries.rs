//! The queries of `C_UnitAurasPrivate` for the private auras of a unit. The rows are
//! `SimState.private_aura_data`, an input of the simulator.

use crate::lua_api::methods::{borrow_state, create_table, table_set, table_set_num};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let public = super::ensure_namespace(state, "C_UnitAurasPrivate")?;
    register_queries(state, public)?;
    #[cfg(modern_retail_api)]
    {
        let secure = super::ensure_secure_namespace(state, "C_UnitAurasPrivate")?;
        register_queries(state, secure)?;
    }
    Ok(())
}

fn register_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAllPrivateAuras",
        get_all_private_auras,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAuraDataByAuraInstanceIDPrivate",
        get_private_aura_data,
    )?;
    // Not in the function lists of the Classic clients.
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPrivateAuraCasterGUID",
        get_private_aura_caster_guid,
    )?;
    Ok(())
}

fn private_entry_table(
    state: &mut LuaState,
    unit: &str,
    entry: &crate::c_api::private_aura_data::PrivateAuraEntry,
) -> Val {
    let table = crate::lua_api::globals::auras::build_aura_table(state, &entry.aura, unit);
    table_set(
        state,
        table,
        "canActivePlayerDispel",
        Val::Bool(entry.can_active_player_dispel),
    );
    table_set(
        state,
        table,
        "hideOnPartyFrames",
        Val::Bool(entry.hide_on_party_frames),
    );
    table
}

fn get_all_private_auras(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let entries = borrow_state(state)?
        .private_aura_data
        .private_auras_by_unit
        .get(&unit)
        .cloned()
        .unwrap_or_default();
    let Val::Table(list) = create_table(state) else {
        unreachable!("new Lua table must be a table")
    };
    for (index, entry) in entries.iter().enumerate() {
        let table = private_entry_table(state, &unit, entry);
        table_set_num(state, list, (index + 1) as f64, table);
    }
    state.push(Val::Table(list));
    Ok(1)
}

fn get_private_aura_data(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let instance_id = i32::from_stack(state, 2)?;
    let entry = borrow_state(state)?
        .private_aura_data
        .aura_data_by_unit
        .get(&unit)
        .and_then(|entries| entries.get(&instance_id))
        .cloned();
    let value = entry.map_or(Val::Nil, |entry| private_entry_table(state, &unit, &entry));
    state.push(value);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_private_aura_caster_guid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let instance_id = i32::from_stack(state, 2)?;
    let guid = borrow_state(state)?
        .private_aura_data
        .aura_data_by_unit
        .get(&unit)
        .and_then(|entries| entries.get(&instance_id))
        .and_then(|entry| entry.source_guid.clone());
    let value = guid.map_or(Val::Nil, |guid| {
        crate::lua_api::methods::create_string(state, &guid)
    });
    state.push(value);
    Ok(1)
}
