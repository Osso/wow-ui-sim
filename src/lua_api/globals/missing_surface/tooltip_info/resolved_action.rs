//! `C_TooltipInfo.GetAction` of a resolved action. A macro shows the resolved spell, item or
//! equipment set with `#showtooltip`, else the macro name. On the original clients a plain
//! slot shows its spell or item here too. See `docs/specs/macro-action-showtooltip.md`.

use super::super::TOOLTIP_TYPE_SPELL;
use super::builders::{
    client_color, empty_tooltip, push_tooltip_line, stamp_data_instance, tooltip_for_item_id,
};
use super::global_text;
use super::spell::{is_collected_toy, tooltip_for_button_spell, tooltip_for_toy_item_id};
use crate::c_api::action_macros::{
    MacroTarget, macro_at_action_slot, resolve_action, resolve_slot_macro, takes_attack_branch,
};
use crate::c_api::c_tooltip_info_equipment_set::push_equipment_set_tooltip;
use crate::c_api::tooltip_data::{insert_first_nested_line, stamp_instance};
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, table_get, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.TooltipDataType.Macro`.
const TOOLTIP_TYPE_MACRO: f64 = 25.0;

/// Pushes the tooltip data of a macro slot, and on the original clients of a spell or item
/// slot. False for another slot.
pub(super) fn push_resolved_action_tooltip(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    if ACTIVE.shares_retail_12_api() {
        return push_macro_data(state, slot);
    }
    let Some(resolved) = resolve_action(state, slot)? else {
        return Ok(false);
    };
    push_shown(state, slot, resolved.shown())?;
    Ok(true)
}

/// Retail, PTR and Forever: all data of a macro slot has the type Macro and the internal key of
/// the macro, here the macro index (clean room answer 243 section 2). False for a slot without
/// a macro.
fn push_macro_data(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    let Some((_, resolved)) = resolve_slot_macro(state, slot)? else {
        return Ok(false);
    };
    let shown = resolved.shown();
    push_shown(state, slot, shown)?;
    let tooltip = state.stack_get(state.top - 1);
    if let Some(target) = shown {
        nest_shown(state, tooltip, target);
    }
    let index = borrow_state(state)?.action_macros.get(&slot).copied();
    table_set(state, tooltip, "type", Val::Num(TOOLTIP_TYPE_MACRO));
    let id = index.map_or(Val::Nil, |index| Val::Num(f64::from(index)));
    table_set(state, tooltip, "id", id);
    stamp_instance(state, tooltip);
    if resolved.re_evaluated() {
        table_set(state, tooltip, "hasDynamicData", Val::Bool(true));
    }
    Ok(true)
}

/// The shown spell or item is the nested block on the first line. The values that only data of
/// the type Item has are removed.
fn nest_shown(state: &mut LuaState, tooltip: Val, target: MacroTarget) {
    let id = match target {
        MacroTarget::Spell(id) | MacroTarget::Item(id) => id,
        MacroTarget::EquipmentSet(id) => id as u32,
    };
    if let Val::Num(shown_type) = table_get(state, tooltip, "type") {
        insert_first_nested_line(state, tooltip, shown_type, id);
    }
    for key in ["guid", "hyperlink", "overrideItemLevel"] {
        table_set(state, tooltip, key, Val::Nil);
    }
}

/// Pushes the data of the shown target. Only a macro shows nothing of its target.
fn push_shown(state: &mut LuaState, slot: u32, shown: Option<MacroTarget>) -> LuaResult<()> {
    let tooltip = match shown {
        Some(MacroTarget::Spell(id)) if takes_attack_branch(id) => attack_tooltip(state)?,
        Some(MacroTarget::Spell(id)) => tooltip_for_button_spell(state, id),
        Some(MacroTarget::Item(id)) if is_collected_toy(state, id) => {
            tooltip_for_toy_item_id(state, id)
        }
        Some(MacroTarget::Item(id)) => tooltip_for_item_id(state, id),
        Some(MacroTarget::EquipmentSet(id)) => {
            push_equipment_set_tooltip(state, id)?;
            return Ok(());
        }
        None => macro_name_tooltip(state, slot)?,
    };
    state.push(tooltip);
    Ok(())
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
