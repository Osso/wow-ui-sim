//! Methods that grant or report permission to change frame attributes.

use crate::lua_api::frame::methods::methods_helpers::can_change_attribute_for;
use crate::lua_api::methods::{borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "CanChangeAttribute", can_change_attribute)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(state, mt, "AllowAttributeChanges", allow_attribute_changes)?;
    }
    Ok(())
}

/// Wrath `SetupUnitButtonConfiguration` (FrameXML/SecureTemplates.lua:691-695)
/// calls this so that the tainted `initialConfigFunction` can set attributes on
/// the new protected child. INFERRED: native behavior is UNKNOWN (clean-room
/// 103). Only a secure caller grants; a tainted call does nothing.
fn allow_attribute_changes(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if rilua::api::state_is_secure(state) {
        borrow_state_mut(state)?.attribute_permissions.grant(id);
    }
    Ok(0)
}

pub fn can_change_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let allowed = can_change_attribute_for(state, id);
    state.push(Val::Bool(allowed));
    Ok(1)
}
