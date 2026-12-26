//! Wrath-only stable globals. The window's state and the functions that Classic shares
//! are in `globals/real/classic_pet_stable.rs`.

use super::super::flag;
use crate::lua_api::globals::real::classic_pet_stable::{pet_in, push_text};
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn is_at_stable_master(state: &mut LuaState) -> LuaResult<u32> {
    let open = borrow_state(state)?.pet_stables_open;
    state.push(flag(open));
    Ok(1)
}

pub(super) fn get_pet_talent_tree(state: &mut LuaState) -> LuaResult<u32> {
    let Some(pet) = pet_in(state, 0)? else {
        return Ok(0);
    };
    push_text(state, pet.text_field("specialization"));
    Ok(1)
}
