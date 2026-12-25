//! `C_TooltipInfo.GetAction` on the original clients. A macro shows the resolved spell, item or
//! equipment set with `#showtooltip`, else the macro name. A plain slot shows its spell or item.
//! See `docs/specs/macro-action-showtooltip.md`.

use super::super::TOOLTIP_TYPE_SPELL;
use super::builders::{
    client_color, empty_tooltip, push_tooltip_line, stamp_data_instance, tooltip_for_item_id,
};
use super::global_text;
use super::spell::tooltip_for_spell_id;
use crate::c_api::action_macros::{
    MacroTarget, is_attack_spell, macro_at_action_slot, resolve_action,
};
use crate::c_api::c_tooltip_info_equipment_set::push_equipment_set_tooltip;
use crate::lua_api::methods::{borrow_state, table_get};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.TooltipDataType.Macro`.
const TOOLTIP_TYPE_MACRO: f64 = 25.0;

/// Pushes the tooltip data of the macro, spell or item in `slot`. False for another slot.
pub(super) fn push_original_action_tooltip(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    let Some(resolved) = resolve_action(state, slot)? else {
        return Ok(false);
    };
    let tooltip = match resolved.shown() {
        Some(MacroTarget::Spell(id)) if is_attack_spell(id) => attack_tooltip(state)?,
        Some(MacroTarget::Spell(id)) => tooltip_for_spell_id(state, id),
        Some(MacroTarget::Item(id)) => tooltip_for_item_id(state, id),
        Some(MacroTarget::EquipmentSet(id)) => {
            push_equipment_set_tooltip(state, id)?;
            return Ok(true);
        }
        // Only a macro shows nothing of its target.
        None => macro_name_tooltip(state, slot)?,
    };
    state.push(tooltip);
    Ok(true)
}

fn attack_tooltip(state: &mut LuaState) -> LuaResult<Val> {
    let text = global_text(state, "ATTACK")
        .ok_or_else(|| rilua::runtime_error("GetAction requires ATTACK"))?;
    one_line_tooltip(state, TOOLTIP_TYPE_SPELL, &text)
}

fn macro_name_tooltip(state: &mut LuaState, slot: u32) -> LuaResult<Val> {
    let name = macro_at_action_slot(&*borrow_state(state)?, slot).map(|entry| entry.name.clone());
    one_line_tooltip(state, TOOLTIP_TYPE_MACRO, &name.unwrap_or_default())
}

/// One line in the highlight color.
fn one_line_tooltip(state: &mut LuaState, data_type: f64, text: &str) -> LuaResult<Val> {
    let highlight = client_color(state, b"HIGHLIGHT_FONT_COLOR")
        .ok_or_else(|| rilua::runtime_error("GetAction requires HIGHLIGHT_FONT_COLOR"))?;
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, data_type);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(state, lines, 1, 0.0, text, Some(highlight), false);
    state.top = saved_top;
    Ok(tooltip)
}
