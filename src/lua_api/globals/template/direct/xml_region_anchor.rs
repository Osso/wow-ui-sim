//! Anchor targets for the generated Lua of XML regions, with the lookup rules
//! and warnings of the direct frame path.

use super::{missing_relative_frame, relative_key_target, warn_anchor_binding_failure};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack, frame_ref,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `(region, relativeKey)`: the target, or nil and a warning.
pub(crate) fn relative_key_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let region = frame_id_from_stack(state, 1)?;
    let key = String::from_stack(state, 2)?;
    let target = relative_key_target(&*borrow_state(state)?, region, &key);
    let target = match target {
        Ok(id) => frame_ref(state, id)?,
        Err(reason) => dropped_anchor(state, region, &reason)?,
    };
    state.push(target);
    Ok(1)
}

/// `(region, global value, relativeTo as written)`: the value when it is a
/// frame or region, or nil and a warning.
pub(crate) fn relative_frame_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let region = frame_id_from_stack(state, 1)?;
    let mut target = stack_val(state, 2);
    if extract_frame_id(state, target).is_none() {
        let attribute = String::from_stack(state, 3)?;
        target = dropped_anchor(state, region, &missing_relative_frame(&attribute))?;
    }
    state.push(target);
    Ok(1)
}

fn dropped_anchor(state: &LuaState, region: u64, reason: &str) -> LuaResult<Val> {
    warn_anchor_binding_failure(&mut *borrow_state_mut(state)?, region, reason);
    Ok(Val::Nil)
}
