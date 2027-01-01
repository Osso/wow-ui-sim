//! `SetItemByID`, `SetSpellByID`, `SetUnit` and `SetHyperlink` where the client itself builds the tooltip.
//! VERIFIED on Mists (clean room answer 345, part 1), INFERRED on Era and Anniversary.
//! Contract: `docs/specs/classic-tooltip-setters.md`.

use super::super::shared::opt_string;
use super::content::c_tooltip_info_method;
use super::content::link_script;
use super::content::show_payload;
use super::owner::usage_error;
use super::shown_item::shown_link;
use crate::c_api::c_tooltip_info_hyperlink::parse::{HyperlinkRequest, parse};
use crate::c_api::item_descriptor::parse_bounded_item_link;
use crate::lua_api::frame::methods::core_state::show_or_hide;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::native_setters::show_item_payload;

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
