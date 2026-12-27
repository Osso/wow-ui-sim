//! The worn items beside an item tooltip: `SetCompareItem`, and `SetHyperlinkCompareItem` of
//! Wrath.
//!
//! VERIFIED for Mists (clean room answers 339, part 3, and 346, part 1); INFERRED for Era, Anniversary and Wrath.
//! Contract: `docs/specs/classic-item-tooltips.md`.

use super::content::{apply_item_below_heading_then_show, c_tooltip_info_method};
use super::line_data::{append_rows, clear_tooltip, require_tooltip_argument};
use super::native_setters::{has_rows, show_item_payload};
use super::owner::{own_in_place, usage_error};
use super::pet_totem::{colored_line, global_text};
use super::shown_item::shown_link;
use crate::c_api::c_tooltip_comparison::{WornComparison, link_stat_changes, worn_comparison};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::global_colors::client_color_argb;
use crate::lua_api::globals::inventory_probes::inventory_item_link;
use crate::lua_api::globals::missing_surface::tooltip_info::format_text;
use crate::lua_api::methods::{borrow_state, create_string, frame_id_from_stack};
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const SIGNATURE: &str = "SetCompareItem(shoppingTooltipTwo, primaryMouseover)";

/// The names of the colors and the format of a change row.
struct Style {
    heading: &'static str,
    increase: &'static str,
    decrease: &'static str,
    /// `None`: the global string `TOOLTIP_ITEM_COMPARE_FORMAT`.
    change_format: Option<&'static str>,
}

/// Wrath has neither the stat colors nor the format string, so its style is INFERRED.
const STYLE: Style = if matches!(ACTIVE, ClientProfile::Wrath) {
    Style {
        heading: "GRAY_FONT_COLOR",
        increase: "GREEN_FONT_COLOR",
        decrease: "RED_FONT_COLOR",
        change_format: Some("|c%s%c%s|r %s"),
    }
} else {
    Style {
        heading: "DISABLED_FONT_COLOR",
        increase: "INCREASE_STAT_COLOR",
        decrease: "DECREASE_STAT_COLOR",
        change_format: None,
    }
};

/// `firstShown, secondShown = first:SetCompareItem(second, source)`. A false result leaves
/// that tooltip as it is. True means that a worn item was found, not that the tooltip shows: hand
/// items set no owner.
pub(super) fn set_compare_item(state: &mut LuaState) -> LuaResult<u32> {
    let first = frame_id_from_stack(state, 1)?;
    let second = tooltip_argument(state, first, 2)?;
    let source = tooltip_argument(state, first, 3)?;
    let shown = shown_link(state, source)?;
    let worn = match &shown {
        Some(link) => worn_comparison(&*borrow_state(state)?, link),
        None => None,
    };
    if let (Some(link), Some(worn)) = (&shown, &worn) {
        let tooltips = worn_tooltips(first, second, worn);
        if worn.in_hands {
            show_hands(state, &tooltips, link, worn)?;
        } else {
            show_pieces(state, &tooltips, link, source)?;
        }
    }
    let second_shown = worn.as_ref().is_some_and(|worn| worn.second.is_some());
    state.push(Val::Bool(worn.is_some()));
    state.push(Val::Bool(second_shown));
    Ok(2)
}

/// `hasComparison = tooltip:SetHyperlinkCompareItem(link, index, shift, owner)` of Wrath: the
/// worn item number `index` for the item of `link`. INFERRED: index 1 and 2 are the first and
/// the second tooltip of `SetCompareItem`. No source shows what index 3 and `shift` select, so
/// index 3 finds no item, and `shift` and `owner` are not read.
pub(super) fn set_hyperlink_compare_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let link = String::from_stack(state, 2)?;
    let index = i32::from_stack(state, 3)?;
    let worn = worn_comparison(&*borrow_state(state)?, &link);
    let slot = worn.and_then(|worn| match index {
        1 => Some(worn.first),
        2 => worn.second,
        _ => None,
    });
    if let Some(slot) = slot {
        clear_tooltip(state, tooltip_id)?;
        show_worn_item(state, tooltip_id, slot)?;
        add_change_rows(state, tooltip_id, &link, slot, None)?;
    }
    state.push(Val::Bool(slot.is_some()));
    Ok(1)
}

fn tooltip_argument(state: &LuaState, tooltip_id: u64, index: i32) -> LuaResult<u64> {
    if !matches!(stack_val(state, index), Val::Table(_)) {
        return Err(usage_error(state, tooltip_id, SIGNATURE)?);
    }
    require_tooltip_argument(state, index, SIGNATURE)
}

/// Each filled tooltip with its worn slot.
fn worn_tooltips(first: u64, second: u64, worn: &WornComparison) -> Vec<(u64, i32)> {
    let mut tooltips = vec![(first, worn.first)];
    tooltips.extend(worn.second.map(|slot| (second, slot)));
    tooltips
}

/// Armor and jewelry: each tooltip is complete before the next one.
fn show_pieces(
    state: &mut LuaState,
    tooltips: &[(u64, i32)],
    link: &str,
    source: u64,
) -> LuaResult<()> {
    for &(tooltip_id, slot) in tooltips {
        clear_tooltip(state, tooltip_id)?;
        own_in_place(state, tooltip_id, source)?;
        show_worn_item(state, tooltip_id, slot)?;
        add_change_rows(state, tooltip_id, link, slot, None)?;
    }
    Ok(())
}

/// Hand items: the changes follow after both items. They are in the first tooltip only when
/// the shown item replaces both.
fn show_hands(
    state: &mut LuaState,
    tooltips: &[(u64, i32)],
    link: &str,
    worn: &WornComparison,
) -> LuaResult<()> {
    for &(tooltip_id, slot) in tooltips {
        clear_tooltip(state, tooltip_id)?;
        show_worn_item(state, tooltip_id, slot)?;
    }
    if worn.combined {
        return add_change_rows(state, tooltips[0].0, link, worn.first, worn.second);
    }
    for &(tooltip_id, slot) in tooltips {
        add_change_rows(state, tooltip_id, link, slot, None)?;
    }
    Ok(())
}

/// An item without a record has no heading, only `RETRIEVING_ITEM_INFO`.
fn show_worn_item(state: &mut LuaState, tooltip_id: u64, slot: i32) -> LuaResult<()> {
    let heading = named_text(state, "CURRENTLY_EQUIPPED")?;
    let heading = colored_line(state, heading, STYLE.heading)?;
    let args = [create_string(state, "player"), Val::Num(f64::from(slot))];
    let tooltip = c_tooltip_info_method(state, "GetInventoryItem", &args)?;
    if ACTIVE.follows_mists_tooltip_rules() && !has_rows(state, tooltip) {
        return show_item_payload(state, tooltip_id, tooltip);
    }
    apply_item_below_heading_then_show(state, tooltip_id, tooltip, heading)?;
    Ok(())
}

/// Adds the changes for the item in `slot`, and also in `also_worn`. No script runs.
fn add_change_rows(
    state: &mut LuaState,
    tooltip_id: u64,
    link: &str,
    slot: i32,
    also_worn: Option<i32>,
) -> LuaResult<()> {
    let Some(worn) = inventory_item_link(state, "player", slot)? else {
        return Ok(());
    };
    let other = match also_worn {
        Some(slot) => inventory_item_link(state, "player", slot)?,
        None => None,
    };
    let changes = link_stat_changes(&*borrow_state(state)?, link.to_owned(), worn, other);
    if changes.is_empty() {
        return Ok(());
    }
    let mut rows = change_heading(state, also_worn.is_some())?;
    for (stat, amount) in changes {
        rows.push(change_row(state, &stat, amount)?);
    }
    append_rows(state, tooltip_id, rows)
}

fn change_heading(state: &mut LuaState, combined: bool) -> LuaResult<Vec<TooltipLine>> {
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

fn change_row(state: &mut LuaState, stat: &str, amount: i64) -> LuaResult<TooltipLine> {
    let (color, sign) = if amount > 0 {
        (STYLE.increase, b'+')
    } else {
        (STYLE.decrease, b'-')
    };
    let color = client_color_argb(state, color)
        .ok_or_else(|| runtime_error(format!("SetCompareItem requires {color}")))?;
    let args = [
        create_string(state, &format!("{color:08x}")),
        Val::Num(f64::from(sign)),
        create_string(state, &amount.unsigned_abs().to_string()),
        create_string(state, stat),
    ];
    let format = match STYLE.change_format {
        Some(format) => format.to_owned(),
        None => named_text(state, "TOOLTIP_ITEM_COMPARE_FORMAT")?,
    };
    let text = format_text(state, &format, &args)?;
    colored_line(state, text, "HIGHLIGHT_FONT_COLOR")
}

fn named_text(state: &mut LuaState, name: &str) -> LuaResult<String> {
    global_text(state, name).ok_or_else(|| runtime_error(format!("SetCompareItem requires {name}")))
}
