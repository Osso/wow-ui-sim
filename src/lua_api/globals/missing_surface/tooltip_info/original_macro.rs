//! `C_TooltipInfo.GetAction` of a macro on the original clients: the resolved spell, item or
//! equipment set with `#showtooltip`, else the macro name. See
//! `docs/specs/macro-action-showtooltip.md`.

use super::builders::{
    client_color, empty_tooltip, push_tooltip_line, stamp_data_instance, tooltip_for_item_id,
};
use super::spell::tooltip_for_spell_id;
use crate::c_api::action_macros::{MacroTarget, resolve_macro_action};
use crate::c_api::c_tooltip_info_equipment_set::push_equipment_set_tooltip;
use crate::lua_api::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.TooltipDataType.Macro`.
const TOOLTIP_TYPE_MACRO: f64 = 25.0;

/// Pushes the tooltip data of the macro in `slot`. False if the slot holds no macro.
pub(super) fn push_original_macro_tooltip(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    let Some((name, resolved)) = resolve_macro_action(state, slot)? else {
        return Ok(false);
    };
    let tooltip = match resolved.shown() {
        Some(MacroTarget::Spell(id)) => tooltip_for_spell_id(state, id),
        Some(MacroTarget::Item(id)) => tooltip_for_item_id(state, id),
        Some(MacroTarget::EquipmentSet(id)) => {
            push_equipment_set_tooltip(state, id)?;
            return Ok(true);
        }
        None => name_tooltip(state, &name)?,
    };
    state.push(tooltip);
    Ok(true)
}

/// One line with the macro name in the highlight color.
fn name_tooltip(state: &mut LuaState, name: &str) -> LuaResult<Val> {
    let highlight = client_color(state, b"HIGHLIGHT_FONT_COLOR")
        .ok_or_else(|| rilua::runtime_error("GetAction requires HIGHLIGHT_FONT_COLOR"))?;
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_MACRO);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(state, lines, 1, 0.0, name, Some(highlight), false);
    state.top = saved_top;
    Ok(tooltip)
}
