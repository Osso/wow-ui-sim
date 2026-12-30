//! Supplied pet action-bar slot projection for rich tooltips.

use crate::c_api::tooltip_getter_args::slot_number;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_line, compose_tooltip, global_text, named_color, tooltip_for_spell,
};
use crate::lua_api::methods::{borrow_state, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Forever TooltipInfoSharedDocumentation.lua:34,107.
const LINE_TYPE_PLAIN: f64 = 0.0;
const TOOLTIP_TYPE_PET_ACTION: f64 = 11.0;

const USAGE: &str = "Usage: local data = C_TooltipInfo.GetPetAction(slot)";

pub(crate) fn get_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = slot_number(state, 1, USAGE)?;
    let (spell_id, command) = {
        let sim = borrow_state(state)?;
        let action = usize::try_from(slot)
            .ok()
            .and_then(|slot| slot.checked_sub(1))
            .and_then(|index| sim.pet_actions.get(index))
            .filter(|action| action.has_action);
        let spell_id = action.and_then(|slot| slot.spell_id).filter(|id| *id != 0);
        let command = action.and_then(|slot| slot.forever_command_strings());
        (spell_id, command)
    };
    let tooltip = match (spell_id, command) {
        (Some(id), _) => tooltip_for_spell(state, id),
        (_, Some((title, body))) => tooltip_for_command(state, title, body),
        _ => Val::Nil,
    };
    state.push(tooltip);
    Ok(1)
}

fn tooltip_for_command(state: &mut LuaState, title_key: &str, body_key: &str) -> Val {
    let Some(title) = global_text(state, title_key) else {
        return Val::Nil;
    };
    // The native builder emits a wrapped second row even on a total body lookup miss.
    let body = global_text(state, body_key).unwrap_or_default();
    let title_color = named_color(state, "HIGHLIGHT_FONT_COLOR");
    let body_color = named_color(state, "NORMAL_FONT_COLOR");
    let tooltip = compose_tooltip(state, TOOLTIP_TYPE_PET_ACTION, None);
    append_line(state, tooltip, LINE_TYPE_PLAIN, &title, title_color);
    let body_line = append_line(state, tooltip, LINE_TYPE_PLAIN, &body, body_color);
    table_set(state, body_line, "wrapText", Val::Bool(true));
    tooltip
}
