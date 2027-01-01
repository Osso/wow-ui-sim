use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_requirement_lines::push_condition_row;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_requirement_lines::push_needs_row;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_requirement_lines::push_reagent_row;
use crate::lua_api::methods::borrow_state;
use crate::spell_requirements::tools;
use crate::spell_requirements::worn_types;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Tools, worn items and form, in this order (clean room answer 592). Return the index of the next row.
pub(super) fn push_requirement_rows(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
) -> LuaResult<i64> {
    let (tools, worn, form) = {
        let sim = borrow_state(state)?;
        (
            tools(&sim, spell_id),
            worn_types(&sim, spell_id),
            sim.shown_form_need(spell_id),
        )
    };
    let index = push_needs_row(state, lines, index, "SPELL_TOTEMS", &tools);
    let index = push_condition_row(state, lines, index, "SPELL_EQUIPPED_ITEM", worn);
    Ok(push_condition_row(
        state,
        lines,
        index,
        "SPELL_REQUIRED_FORM",
        form,
    ))
}
