//! Supplied slot visibility for the original wardrobe model selection.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        let ns = super::ensure_namespace(state, "C_PlayerInfo")?;
        table_set_rust_fn_static(state, ns, "HasVisibleInvSlot", has_visible_slot)?;
    }
    Ok(())
}

// PlayerInfoDocumentation.lua:191 (Retail and Forever). INFERRED: no supplied visible slot returns false.
fn has_visible_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let visible = borrow_state(state)?
        .visible_inventory_slots
        .get(&slot)
        .copied()
        .unwrap_or(false);
    state.push(Val::Bool(visible));
    Ok(1)
}
