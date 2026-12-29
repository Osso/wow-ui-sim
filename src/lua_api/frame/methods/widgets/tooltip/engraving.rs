//! `GameTooltip:SetEngravingRune` of the engraving window (Blizzard_EngravingUI.lua).
//! INFERRED: the native content is unknown, so only the rune name is shown.
use super::content::{run_script_then_show, set_tooltip_single_line};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn set_engraving_rune(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let id = i32::from_stack(state, 2)?;
    let name = borrow_state(state)?
        .engraving
        .runes
        .iter()
        .find(|rune| rune.data.skill_line_ability_id == id)
        .map(|rune| rune.data.name.clone());
    if let Some(name) = name {
        set_tooltip_single_line(state, tooltip_id, name, None)?;
        run_script_then_show(state, tooltip_id, None)?;
    }
    Ok(0)
}
