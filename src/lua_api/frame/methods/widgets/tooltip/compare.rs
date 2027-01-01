use super::line_data::append_rows;
use super::line_data::clear_tooltip;
use super::owner::own_in_place;
use super::pet_totem::colored_line;
use super::shown_item::shown_link;
use crate::c_api::c_tooltip_comparison::{
    WornComparison, change_texts, link_stat_changes, worn_comparison,
};
use crate::lua_api::globals::inventory_probes::inventory_item_link;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_frames::lua_api::frame::methods::widgets::tooltip::compare::change_heading;
use sim_frames::lua_api::frame::methods::widgets::tooltip::compare::show_worn_item;
use sim_frames::lua_api::frame::methods::widgets::tooltip::compare::tooltip_argument;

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
    for text in change_texts(state, &changes)? {
        rows.push(colored_line(state, text, "HIGHLIGHT_FONT_COLOR")?);
    }
    append_rows(state, tooltip_id, rows)
}
