//! The global `SetBarSlotFromIntro(slot)` of Era, Mists and Retail. The stock `IconIntroAnimation.lua`
//! calls it at the end of its animation. See `docs/specs/spell-auto-place.md`.

use crate::c_api::helpers::parse_numeric_string;
use crate::lua_api::globals::admin::publish_slot_changes;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "SetBarSlotFromIntro",
        set_bar_slot_from_intro,
    )
}

fn set_bar_slot_from_intro(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    let written = {
        let mut sim = borrow_state_mut(state)?;
        crate::spell_auto_place::take_from_queue(&mut sim, slot)
    };
    if written {
        publish_slot_changes(state, &[slot])?;
    }
    Ok(0)
}

fn read_slot(state: &LuaState) -> LuaResult<u32> {
    let number = match stack_val(state, 1) {
        Val::Num(number) => Some(number),
        Val::Str(text) => {
            let text = state.gc.string_arena.get(text);
            text.and_then(|text| parse_numeric_string(text.data()))
        }
        _ => None,
    };
    let number =
        number.ok_or_else(|| plain_usage_error(state, "Usage: SetBarSlotFromIntro(slot)"))?;
    Ok(number as u32)
}
