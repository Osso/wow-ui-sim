//! Retail housing preview session; placed preview count is a host observation.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::HousingState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail HousingDecorUIDocumentation.lua:37–44, 213–219, 326–333.
    for (name, callback) in [
        ("EnterPreviewState", enter as rilua::RustFn),
        ("ExitPreviewState", exit),
        ("IsPreviewState", is_active),
        ("GetNumPreviewDecor", placement_count),
    ] {
        table_set_rust_fn_static(state, namespace, name, callback)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingPreviewDecorCount", supply_placement_count)
}

fn enter(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.preview_active = true;
    Ok(0)
}

fn exit(state: &mut LuaState) -> LuaResult<u32> {
    clear_session(&mut borrow_state_mut(state)?.housing);
    Ok(0)
}

pub(super) fn clear_session(housing: &mut HousingState) {
    housing.preview_active = false;
    housing.preview_decor_count = 0;
}

fn is_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.housing.preview_active;
    state.push(Val::Bool(active));
    Ok(1)
}

fn placement_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        if sim.housing.preview_active {
            sim.housing.preview_decor_count
        } else {
            0
        }
    };
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn supply_placement_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if !sim.housing.preview_active {
        return Err(rilua::runtime_error(
            "SetHousingPreviewDecorCount requires an active preview session",
        ));
    }
    sim.housing.preview_decor_count = count;
    Ok(0)
}
