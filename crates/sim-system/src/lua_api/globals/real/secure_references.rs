//! `StoreSecureReference`: the private names of frames that native group finder code reads.
//! See `docs/specs/secure-references.md`.

use crate::lua_api::methods::{borrow_state_mut, extract_frame_id};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "StoreSecureReference", store_secure_reference)?;
    Ok(())
}

fn store_secure_reference(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Str(_) | Val::Num(_)) {
        return Err(plain_usage_error(
            state,
            "Usage: StoreSecureReference(\"name\", obj)",
        ));
    }
    let name = String::from_stack(state, 1)?;
    // UNKNOWN: the native result for a value that is not a frame. It names nothing here.
    if let Some(frame) = extract_frame_id(state, stack_val(state, 2)) {
        borrow_state_mut(state)?
            .secure_references
            .store(&name, frame);
    }
    Ok(0)
}
