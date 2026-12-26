//! The named row FontStrings (`<tooltip>TextLeftN`, `<tooltip>TextRightN`) that Lua reads.

use super::line_data::show_reused_tooltip_line;
use super::line_frames::{find_existing_tooltip_line_id, sync_tooltip_line_frame};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The clients whose `GameTooltipTemplate.xml` declares each row hidden: a row is shown
/// only while it has text.
pub(super) fn rows_show_with_text() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Wrath
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    )
}

/// Retail and PTR get their content through the vendor data handler, which adds each row
/// with `AddLine`; only the other clients replace all rows at once. A row that Retail and
/// PTR already show takes its new content also here.
pub(super) fn sync_replaced_rows(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
        return rewrite_present_rows(state, tooltip_id);
    }
    sync_rows(state, tooltip_id)
}

fn rewrite_present_rows(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    for index in 1..=row_count(state, tooltip_id)? {
        for right in [false, true] {
            if find_existing_tooltip_line_id(state, tooltip_id, right, index).is_some() {
                show_reused_tooltip_line(state, tooltip_id, right, index)?;
            }
        }
    }
    Ok(())
}

fn row_count(state: &LuaState, tooltip_id: u64) -> LuaResult<usize> {
    let sim = borrow_state(state)?;
    Ok(sim.tooltips.get(&tooltip_id).map_or(0, |td| td.lines.len()))
}

/// Write each data row to its `TextLeftN` and `TextRightN`, and empty the rows after them.
/// Forever clears only active rows (docs/specs/tooltip-owner-lifecycle.md).
fn sync_rows(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    let count = row_count(state, tooltip_id)?;
    for index in 1..=count {
        sync_tooltip_line_frame(state, tooltip_id, false, index)?;
        sync_tooltip_line_frame(state, tooltip_id, true, index)?;
    }
    if rows_show_with_text() {
        let mut sim = borrow_state_mut(state)?;
        clear_rows_after(&mut sim, tooltip_id, count);
    }
    Ok(())
}

/// Empty and hide the line FontStrings that no data row uses.
pub(super) fn clear_rows_after(sim: &mut SimState, tooltip_id: u64, count: usize) {
    let Some(td) = sim.tooltips.get(&tooltip_id) else {
        return;
    };
    let left = td.left_line_ids.iter().skip(count);
    let right = td.right_line_ids.iter().skip(count);
    let unused: Vec<u64> = left.chain(right).copied().collect();
    super::line_data::clear_cached_tooltip_line_text(sim, &unused);
    super::line_data::reset_tooltip_lines(sim, &unused);
}
