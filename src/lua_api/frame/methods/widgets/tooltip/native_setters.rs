//! `SetItemByID`, `SetSpellByID`, `SetUnit` and `SetHyperlink` where the client itself builds the tooltip.
//! VERIFIED on Mists (clean room answer 345, part 1), INFERRED on Era and Anniversary.
//! Contract: `docs/specs/classic-tooltip-setters.md`.

use super::super::shared::opt_string;
use super::content::{c_tooltip_info_method, link_script, lua_number, show_payload};
use super::line_data::clear_tooltip;
use super::line_frames::table_array_get;
use super::owner::usage_error;
use super::shown_item::shown_link;
use crate::c_api::c_tooltip_info_hyperlink::parse::{HyperlinkRequest, parse};
use crate::c_api::item_descriptor::parse_bounded_item_link;
use crate::c_api::spell_overrides::replacement;
use crate::lua_api::frame::methods::core_state::show_or_hide;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    build_unresolved_conversion_item_tooltip, unit_guid,
};
use crate::lua_api::methods::{borrow_state, create_string, table_get};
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
pub(super) fn show_item_payload(
    state: &mut LuaState,
    tooltip_id: u64,
    payload: Val,
) -> LuaResult<()> {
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

/// Returns no value. A link that the parser does not know changes nothing; the client raises
/// an error for an unknown type, and the parser cannot tell it from a type without a model.
pub(super) fn set_hyperlink(state: &mut LuaState, tooltip_id: u64) -> LuaResult<u32> {
    let Some(link) = opt_string(state, 2) else {
        return Err(usage_error(state, tooltip_id, "SetHyperlink(link)")?);
    };
    let Some(request) = parse(&link, None, None, false, 0).filter(names_a_record) else {
        return Ok(0);
    };
    if shows_item_of(state, tooltip_id, &request)? {
        show_or_hide(state, tooltip_id, false)?;
        return Ok(0);
    }
    let args = [
        create_string(state, &link),
        stack_val(state, 3),
        stack_val(state, 4),
        stack_val(state, 5),
    ];
    let payload = c_tooltip_info_method(state, "GetHyperlink", &args)?;
    if let HyperlinkRequest::Item(_) = request {
        show_item_payload(state, tooltip_id, payload)?;
        return Ok(0);
    }
    let spell_id = match &request {
        HyperlinkRequest::Spell(spell) => Some(spell.spell_id),
        _ => None,
    };
    // A link that only sends a request has no payload.
    if matches!(payload, Val::Table(_)) {
        let script = link_script(&request);
        show_payload(state, tooltip_id, payload, spell_id, script)?;
    }
    Ok(0)
}

/// An ID of zero or less changes nothing. The parser wraps a negative ID.
fn names_a_record(request: &HyperlinkRequest) -> bool {
    let id = match request {
        HyperlinkRequest::Item(item) => item.link.descriptor.item_id,
        HyperlinkRequest::Spell(spell) => spell.spell_id,
        HyperlinkRequest::Currency { id, .. } | HyperlinkRequest::Single { id, .. } => *id,
        _ => return true,
    };
    id as i32 > 0
}

/// The link of the item that the visible tooltip shows hides it. INFERRED: the item ID decides.
fn shows_item_of(state: &LuaState, tooltip_id: u64, request: &HyperlinkRequest) -> LuaResult<bool> {
    let HyperlinkRequest::Item(item) = request else {
        return Ok(false);
    };
    let frame_is_shown = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(tooltip_id);
        frame.is_some_and(|frame| frame.visible)
    };
    let shown = shown_link(state, tooltip_id)?.and_then(|link| parse_bounded_item_link(&link));
    let item_id = item.link.descriptor.item_id;
    Ok(frame_is_shown && shown.is_some_and(|shown| shown.descriptor.item_id == item_id))
}
