//! INFERRED: local preview visibility follows the cart's selected item GUIDs.
//! Both modern pins declare HousingCatalogUIDocumentation.lua:346,415.
//! Older profiles retain the same previously published simulator surface.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn is_shown(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let shown = borrow_state(state)?
        .housing
        .catalog
        .shown_preview_guids
        .contains(&guid);
    state.push(Val::Bool(shown));
    Ok(1)
}

pub(super) fn set_shown(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let shown = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let guids = &mut sim.housing.catalog.shown_preview_guids;
    if shown {
        guids.insert(guid);
    } else {
        guids.remove(&guid);
    }
    Ok(0)
}
