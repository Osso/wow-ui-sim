//! Mount usability projection. Retail and Forever MountJournalDocumentation.lua:340–355.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, IntoStack};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn get_mount_usability_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let mount_id = u32::from_stack(state, 1)?;
    let _check_indoors = bool::from_stack(state, 2)?;
    let usable = borrow_state(state)?
        .world
        .mounts
        .iter()
        .find(|mount| mount.mount_id == mount_id)
        .map(|mount| mount.is_usable);
    let Some(usable) = usable else {
        return Ok(0);
    };
    // Indoor restrictions and their error strings are not modeled.
    (usable, Val::Nil).into_stack(state)
}
