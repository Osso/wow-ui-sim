#[cfg(not(feature = "client-wrath"))]
use crate::c_api::helpers::ensure_namespace;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
use rilua::{LuaResult, Val};

#[cfg(not(feature = "client-wrath"))]
pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PaperDollInfo")?;
    table_set_rust_fn_static(state, namespace, "IsRangedSlotShown", is_ranged_slot_shown)
}

#[cfg(not(feature = "client-wrath"))]
fn is_ranged_slot_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.ranged_slot.shown;
    state.push(Val::Bool(shown));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRangedSlotShown", set_ranged_slot_shown)
}

#[cfg(not(feature = "client-wrath"))]
fn set_ranged_slot_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.ranged_slot.shown = shown;
    Ok(0)
}
