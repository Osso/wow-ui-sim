//! The worn items beside an item tooltip: `SetCompareItem`, and `SetHyperlinkCompareItem` of
//! Wrath.
//!
//! VERIFIED for Mists (clean room answers 339, part 3, and 346, part 1); INFERRED for Era, Anniversary and Wrath.
//! Contract: `docs/specs/classic-item-tooltips.md`.

use super::content::{apply_item_below_heading_then_show, c_tooltip_info_method};
use super::line_data::require_tooltip_argument;
use super::native_setters::{has_rows, show_item_payload};
use super::owner::usage_error;
use super::pet_totem::{colored_line, global_text};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::create_string;
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const SIGNATURE: &str = "SetCompareItem(shoppingTooltipTwo, primaryMouseover)";

/// Wrath does not have the color of the other clients, so its color is INFERRED.
const HEADING_COLOR: &str = if matches!(ACTIVE, ClientProfile::Wrath) {
    "GRAY_FONT_COLOR"
} else {
    "DISABLED_FONT_COLOR"
};

pub fn tooltip_argument(state: &LuaState, tooltip_id: u64, index: i32) -> LuaResult<u64> {
    if !matches!(stack_val(state, index), Val::Table(_)) {
        return Err(usage_error(state, tooltip_id, SIGNATURE)?);
    }
    require_tooltip_argument(state, index, SIGNATURE)
}

/// An item without a record has no heading, only `RETRIEVING_ITEM_INFO`.
pub fn show_worn_item(state: &mut LuaState, tooltip_id: u64, slot: i32) -> LuaResult<()> {
    let heading = named_text(state, "CURRENTLY_EQUIPPED")?;
    let heading = colored_line(state, heading, HEADING_COLOR)?;
    let args = [create_string(state, "player"), Val::Num(f64::from(slot))];
    let tooltip = c_tooltip_info_method(state, "GetInventoryItem", &args)?;
    if ACTIVE.follows_mists_tooltip_rules() && !has_rows(state, tooltip) {
        return show_item_payload(state, tooltip_id, tooltip);
    }
    apply_item_below_heading_then_show(state, tooltip_id, tooltip, heading)?;
    Ok(())
}

pub fn change_heading(state: &mut LuaState, combined: bool) -> LuaResult<Vec<TooltipLine>> {
    let text = named_text(
        state,
        if combined {
            "ITEM_DELTA_MULTIPLE_COMPARISON_DESCRIPTION"
        } else {
            "ITEM_DELTA_DESCRIPTION"
        },
    )?;
    let blank = colored_line(state, " ".to_owned(), "NORMAL_FONT_COLOR")?;
    let description = colored_line(state, text, "NORMAL_FONT_COLOR")?;
    Ok(vec![
        blank,
        TooltipLine {
            wrap: true,
            ..description
        },
    ])
}

fn named_text(state: &mut LuaState, name: &str) -> LuaResult<String> {
    global_text(state, name).ok_or_else(|| runtime_error(format!("SetCompareItem requires {name}")))
}
