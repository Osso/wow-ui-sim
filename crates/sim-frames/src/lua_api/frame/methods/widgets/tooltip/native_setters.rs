use super::content::c_tooltip_info_method;
use super::content::lua_number;
use super::content::show_payload;
use super::line_data::clear_tooltip;
use super::line_frames::table_array_get;
use super::owner::usage_error;
use crate::c_api::spell_overrides::replacement;
use crate::lua_api::frame::methods::core_state::show_or_hide;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    build_unresolved_conversion_item_tooltip, unit_guid,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const ITEM_SCRIPT: &str = "OnTooltipSetItem";
const SPELL_SCRIPT: &str = "OnTooltipSetSpell";

/// The result is true only for a cooldown or another timed line (INFERRED). No item tooltip
/// has such a line here.
pub(super) fn set_item_by_id(state: &mut LuaState, tooltip_id: u64) -> LuaResult<u32> {
    let item_id = lua_number(state, stack_val(state, 2)).filter(|&id| id >= 0.0);
    let Some(item_id) = item_id else {
        return Err(usage_error(state, tooltip_id, "SetItemByID(ID)")?);
    };
    let payload = c_tooltip_info_method(state, "GetItemByID", &[Val::Num(item_id)])?;
    show_item_payload(state, tooltip_id, payload)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// An item without data has one row, `RETRIEVING_ITEM_INFO`.
pub fn show_item_payload(state: &mut LuaState, tooltip_id: u64, payload: Val) -> LuaResult<()> {
    let payload = if has_rows(state, payload) {
        payload
    } else {
        build_unresolved_conversion_item_tooltip(state)
    };
    show_payload(state, tooltip_id, payload, None, Some(ITEM_SCRIPT))
}

pub(super) fn has_rows(state: &mut LuaState, payload: Val) -> bool {
    let lines = table_get(state, payload, "lines");
    matches!(table_array_get(state, lines, 1), Val::Table(_))
}

/// The result is false without a spell record, else true (INFERRED).
pub(super) fn set_spell_by_id(state: &mut LuaState, tooltip_id: u64) -> LuaResult<u32> {
    let spell_id = lua_number(state, stack_val(state, 2)).filter(|&id| id >= 0.0);
    let Some(spell_id) = spell_id else {
        let name = {
            let sim = borrow_state(state)?;
            let frame = sim.widgets.get(tooltip_id);
            frame.and_then(|frame| frame.name.clone())
        };
        let name = name.as_deref().unwrap_or("GameTooltip");
        return Err(runtime_error(format!(
            "Invalid spell ID in {name}:SetSpellByID"
        )));
    };
    // The spell, `isPet` and `showSubtext`.
    let arguments = [Val::Num(spell_id), stack_val(state, 3), stack_val(state, 4)];
    let payload = c_tooltip_info_method(state, "GetSpellByID", &arguments)?;
    let known = has_rows(state, payload);
    if known {
        // VERIFIED on Mists (clean room answer 241): `GetSpell` gives the resolved spell.
        let shown = replacement(&*borrow_state(state)?, spell_id as u32);
        show_payload(state, tooltip_id, payload, Some(shown), Some(SPELL_SCRIPT))?;
    } else {
        clear_tooltip(state, tooltip_id)?;
        show_or_hide(state, tooltip_id, false)?;
    }
    state.push(Val::Bool(known));
    Ok(1)
}

/// Without a GUID, `SetUnit` changes nothing. A missing unit is an error.
pub(super) fn unit_has_guid(
    state: &LuaState,
    tooltip_id: u64,
    unit: &Option<String>,
) -> LuaResult<bool> {
    match unit {
        Some(unit) => Ok(unit_guid(state, unit).is_some()),
        None => {
            let signature = "SetUnit(\"unit\"[, hideStatus])";
            Err(usage_error(state, tooltip_id, signature)?)
        }
    }
}
