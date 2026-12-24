//! Mists legacy reputation globals over the shared C_Reputation scenario rows.
use super::helpers::set_table_array;
use crate::global_strings::get_global_string;
use crate::lua_api::frame::methods::methods_helpers::numeric_f64;
use crate::lua_api::globals::real::reputation_placeholder_rows::{
    push_header_without_record, push_missing_row, push_row,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get_static, table_set_static,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use std::cmp::Ordering;

const ROW_CHANGES: &[(&str, RustFn)] = &[
    ("FactionToggleAtWar", faction_toggle_at_war),
    ("IsFactionInactive", is_faction_inactive),
    ("SetFactionActive", set_faction_active),
    ("SetFactionInactive", set_faction_inactive),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    for &(name, function) in ROW_CHANGES {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    table_set_rust_fn_static(state, state.global, "GetNumFactions", get_num_factions)?;
    table_set_rust_fn_static(state, state.global, "GetFactionInfo", get_faction_info)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "CollapseFactionHeader",
        collapse_faction_header,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "ExpandFactionHeader",
        expand_faction_header,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "CollapseAllFactionHeaders",
        collapse_all_faction_headers,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "ExpandAllFactionHeaders",
        expand_all_faction_headers,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSelectedFaction",
        get_selected_faction,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "SetSelectedFaction",
        set_selected_faction,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "SetWatchedFactionIndex",
        set_watched_faction_index,
    )
}

const DEFAULT_HEADER_SORT_VALUE: f64 = 0.0;
const LEGACY_HEADER_GROUP_KEY: &str = "__wowLegacyReputationHeader";
/// The watched reputation index of a player that watches nothing (INFERRED server value).
const NO_WATCHED_REPUTATION: i16 = -1;
/// The header row in `__wow_reputation_state` that owns the rows with `isInactive`.
const INACTIVE_HEADER_KEY: &str = "inactiveHeader";

struct ReputationRow {
    value: Val,
    name: Option<Vec<u8>>,
    has_record: bool,
}

struct ReputationGroup {
    header: ReputationRow,
    is_special: bool,
    sort_value: f64,
    collapsed: bool,
    rows: Vec<ReputationRow>,
}

struct ReputationList {
    rows: Vec<Val>,
    visible_count: usize,
}

fn reputation_state(state: &mut LuaState) -> Val {
    table_get_static(state, Val::Table(state.global), "__wow_reputation_state")
}

fn rebuild_faction_list(state: &mut LuaState) -> ReputationList {
    let state_table = reputation_state(state);
    let rows_table = table_get_static(state, state_table, "factions");
    let input_rows = read_faction_rows(state, rows_table);
    let input_count = input_rows.len();
    let (active_rows, inactive_rows) = split_inactive_rows(state, state_table, input_rows);
    let (leading_rows, mut groups) = assign_faction_groups(state, active_rows);
    groups.sort_unstable_by(compare_reputation_groups);
    groups.extend(inactive_group(state, state_table, inactive_rows));

    let list = flatten_groups(&leading_rows, groups);
    for (index, row) in list.rows.iter().copied().enumerate() {
        set_table_array(state, rows_table, index as i64 + 1, row);
    }
    for index in list.rows.len()..input_count {
        set_table_array(state, rows_table, index as i64 + 1, Val::Nil);
    }
    list
}

/// The Inactive header is not an input row: it exists while a faction is inactive. A header
/// with `isInactive` keeps its place; the native place is UNKNOWN.
fn split_inactive_rows(
    state: &mut LuaState,
    state_table: Val,
    mut rows: Vec<Val>,
) -> (Vec<Val>, Vec<Val>) {
    let header = table_get_static(state, state_table, INACTIVE_HEADER_KEY);
    rows.retain(|&row| row != header);
    rows.into_iter()
        .partition(|&row| is_header(state, row) || !boolean_field(state, row, "isInactive"))
}

/// INFERRED: the Inactive header is the last header, as on the other classic clients.
fn inactive_group(
    state: &mut LuaState,
    state_table: Val,
    rows: Vec<Val>,
) -> Option<ReputationGroup> {
    if rows.is_empty() {
        return None;
    }
    let header = inactive_header(state, state_table);
    let mut group = read_reputation_group(state, header);
    for row in rows {
        group.rows.push(read_reputation_row(state, row));
    }
    Some(group)
}

/// `C_Reputation` gives the same row. INFERRED from Retail 12.1.5: reaction 2 and an
/// empty bar.
fn inactive_header(state: &mut LuaState, state_table: Val) -> Val {
    let existing = table_get_static(state, state_table, INACTIVE_HEADER_KEY);
    if existing != Val::Nil {
        return existing;
    }
    let header = create_table(state);
    table_set_static(state, state_table, INACTIVE_HEADER_KEY, header);
    let name = get_global_string("FACTION_INACTIVE").expect("Mists global string");
    for (key, text) in [("name", name), ("description", "")] {
        let text = create_string(state, text);
        table_set_static(state, header, key, text);
    }
    for (key, value) in [
        ("factionID", 0.0),
        ("reaction", 2.0),
        ("currentReactionThreshold", 0.0),
        ("nextReactionThreshold", 0.0),
        ("currentStanding", 0.0),
    ] {
        table_set_static(state, header, key, Val::Num(value));
    }
    table_set_static(state, header, "isHeader", Val::Bool(true));
    table_set_static(state, header, "isCollapsed", Val::Bool(false));
    header
}

fn flatten_groups(leading_rows: &[ReputationRow], groups: Vec<ReputationGroup>) -> ReputationList {
    let mut visible_rows: Vec<Val> = leading_rows.iter().map(|row| row.value).collect();
    let mut hidden_rows = Vec::new();
    for mut group in groups {
        sort_reputation_rows(&mut group.rows);
        visible_rows.push(group.header.value);
        if group.collapsed {
            // Native cross-group hidden order is undefined; this is storage order only.
            hidden_rows.extend(group.rows.drain(..).map(|row| row.value));
        } else {
            visible_rows.extend(group.rows.drain(..).map(|row| row.value));
        }
    }

    let visible_count = visible_rows.len();
    visible_rows.extend(hidden_rows);
    ReputationList {
        rows: visible_rows,
        visible_count,
    }
}

fn read_faction_rows(state: &LuaState, rows: Val) -> Vec<Val> {
    let mut result = Vec::new();
    let mut index = 1;
    loop {
        let row = integer_table_value(state, rows, index);
        if row == Val::Nil {
            return result;
        }
        result.push(row);
        index += 1;
    }
}

fn integer_table_value(state: &LuaState, table: Val, index: i32) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get_int(i64::from(index)))
        .unwrap_or(Val::Nil)
}

fn assign_faction_groups(
    state: &mut LuaState,
    rows: Vec<Val>,
) -> (Vec<ReputationRow>, Vec<ReputationGroup>) {
    let mut leading_rows = Vec::new();
    let mut groups = Vec::new();
    let mut current_group = None;

    for row in rows {
        if is_header(state, row) {
            groups.push(read_reputation_group(state, row));
            current_group = Some(groups.len() - 1);
            continue;
        }
        assign_reputation_row(state, row, &mut groups, current_group, &mut leading_rows);
    }

    (leading_rows, groups)
}

fn read_reputation_group(state: &mut LuaState, row: Val) -> ReputationGroup {
    ReputationGroup {
        header: read_reputation_row(state, row),
        is_special: boolean_field(state, row, "isSpecialHeader"),
        // The native numeric field is sorted descending; Expansion is inferred.
        // `headerSortValue` is simulator fixture metadata, not a claimed native name.
        sort_value: number_or(state, row, "headerSortValue", DEFAULT_HEADER_SORT_VALUE),
        collapsed: is_collapsed(state, row),
        rows: Vec::new(),
    }
}

fn assign_reputation_row(
    state: &mut LuaState,
    row: Val,
    groups: &mut [ReputationGroup],
    current_group: Option<usize>,
    leading_rows: &mut Vec<ReputationRow>,
) {
    let faction = read_reputation_row(state, row);
    let existing_header = table_get_static(state, row, LEGACY_HEADER_GROUP_KEY);
    let group_index = groups
        .iter()
        .position(|group| group.header.value == existing_header)
        .or(current_group);
    if let Some(group_index) = group_index {
        let header = groups[group_index].header.value;
        table_set_static(state, row, LEGACY_HEADER_GROUP_KEY, header);
        groups[group_index].rows.push(faction);
    } else {
        leading_rows.push(faction);
    }
}

fn read_reputation_row(state: &mut LuaState, row: Val) -> ReputationRow {
    ReputationRow {
        value: row,
        name: read_string_field(state, row, "name"),
        has_record: has_record(state, row),
    }
}

/// A nonzero scenario factionID marks a record-backed row (INFERRED mapping).
fn has_record(state: &mut LuaState, row: Val) -> bool {
    number_field(state, row, "factionID").is_some_and(|id| id != 0.0)
}

fn read_string_field(state: &mut LuaState, row: Val, key: &'static str) -> Option<Vec<u8>> {
    let Val::Str(reference) = table_get_static(state, row, key) else {
        return None;
    };
    state
        .gc
        .string_arena
        .get(reference)
        .map(|string| string.data().to_vec())
}

fn compare_reputation_groups(left: &ReputationGroup, right: &ReputationGroup) -> Ordering {
    right
        .is_special
        .cmp(&left.is_special)
        .then_with(|| right.sort_value.total_cmp(&left.sort_value))
        .then_with(|| left.header.name.cmp(&right.header.name))
        .then_with(|| right.header.has_record.cmp(&left.header.has_record))
}

fn sort_reputation_rows(rows: &mut Vec<ReputationRow>) {
    let (mut named_rows, missing_records): (Vec<_>, Vec<_>) = std::mem::take(rows)
        .into_iter()
        .partition(|row| row.has_record && row.name.is_some());
    named_rows.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    rows.extend(named_rows);
    rows.extend(missing_records);
}

fn is_header(state: &mut LuaState, row: Val) -> bool {
    matches!(table_get_static(state, row, "isHeader"), Val::Bool(true))
}

fn is_collapsed(state: &mut LuaState, row: Val) -> bool {
    matches!(table_get_static(state, row, "isCollapsed"), Val::Bool(true))
}

fn number_field(state: &mut LuaState, row: Val, key: &'static str) -> Option<f64> {
    match table_get_static(state, row, key) {
        Val::Num(value) => Some(value),
        _ => None,
    }
}

fn number_or(state: &mut LuaState, row: Val, key: &'static str, default: f64) -> f64 {
    number_field(state, row, key).unwrap_or(default)
}

fn boolean_field(state: &mut LuaState, row: Val, key: &'static str) -> bool {
    matches!(table_get_static(state, row, key), Val::Bool(true))
}

fn get_num_factions(state: &mut LuaState) -> LuaResult<u32> {
    let list = rebuild_faction_list(state);
    state.push(Val::Num(list.visible_count as f64));
    Ok(1)
}

fn row_at(rows: &[Val], index: i32) -> Option<Val> {
    let offset = usize::try_from(index.checked_sub(1)?).ok()?;
    rows.get(offset).copied()
}

/// A number or a numeric string; the fraction is cut.
fn read_faction_index(state: &LuaState, usage: &str) -> LuaResult<i32> {
    numeric_f64(state, stack_val(state, 1))
        .map(|index| index as i32)
        .ok_or_else(|| runtime_error(usage))
}

/// The index limit is all rows, thus an index above `GetNumFactions` gives a hidden row. An
/// index outside all rows reads faction ID 0: the "Other" header, if the list has it. The
/// native result for exactly one row above all rows is UNKNOWN.
fn get_faction_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_faction_index(state, "Usage: GetFactionInfo(index)")?;
    let list = rebuild_faction_list(state);
    let row = row_at(&list.rows, index).or_else(|| {
        list.rows
            .iter()
            .copied()
            .find(|&row| is_header_without_record(state, row) && is_named_other(state, row))
    });
    Ok(match row {
        None => push_missing_row(state),
        Some(row) if is_header_without_record(state, row) => {
            let name = table_get_static(state, row, "name");
            let collapsed = is_collapsed(state, row);
            push_header_without_record(state, name, collapsed)
        }
        Some(row) => push_faction_info(state, row)?,
    })
}

fn is_header_without_record(state: &mut LuaState, row: Val) -> bool {
    is_header(state, row) && !has_record(state, row)
}

fn is_named_other(state: &mut LuaState, row: Val) -> bool {
    let other = get_global_string("FACTION_OTHER").map(str::as_bytes);
    read_string_field(state, row, "name").as_deref() == other
}

fn push_faction_info(state: &mut LuaState, row: Val) -> LuaResult<u32> {
    let name = table_get_static(state, row, "name");
    let description = match table_get_static(state, row, "description") {
        Val::Nil | Val::Bool(false) => create_string(state, ""),
        value => value,
    };
    let mut values = vec![name, description];
    values.extend(standing_values(state, row));
    let is_watched = is_watched(state, row)?;
    values.extend(row_flags(state, row, is_watched));
    Ok(push_row(state, &values))
}

/// `standingID, barMin, barMax, barValue`. A record without reputation is neutral with 0
/// of 3000.
fn standing_values(state: &mut LuaState, row: Val) -> [Val; 4] {
    let standing_id = number_field(state, row, "reaction")
        .or_else(|| number_field(state, row, "standing"))
        .filter(|standing_id| (1.0..=8.0).contains(standing_id))
        .unwrap_or(4.0);
    let bar_min = number_field(state, row, "currentReactionThreshold")
        .or_else(|| number_field(state, row, "bottom"))
        .unwrap_or(0.0);
    let default_bar_max = if is_header(state, row) { 3000.0 } else { 0.0 };
    let bar_max = number_field(state, row, "nextReactionThreshold")
        .or_else(|| number_field(state, row, "topValue"))
        .or_else(|| number_field(state, row, "top"))
        .unwrap_or(default_bar_max);
    let bar_value = number_field(state, row, "currentStanding")
        .or_else(|| number_field(state, row, "standing"))
        .unwrap_or(0.0);
    [standing_id, bar_min, bar_max, bar_value].map(Val::Num)
}

/// The row's reputation index is the watched index of the player. Index -1 also matches: it
/// has no guard. A row without `reputationIndex` supplies no index.
fn is_watched(state: &mut LuaState, row: Val) -> LuaResult<bool> {
    let watched_index = borrow_state(state)?
        .last_watched_reputation_slot_request
        .unwrap_or(NO_WATCHED_REPUTATION);
    Ok(number_field(state, row, "reputationIndex") == Some(f64::from(watched_index)))
}

/// Results 7 to 16. INFERRED: the names of the last two booleans.
fn row_flags(state: &mut LuaState, row: Val, is_watched: bool) -> [Val; 10] {
    let is_header = is_header(state, row);
    // A header record without a reputation slot has no flag that prevents war.
    let can_toggle_at_war = match table_get_static(state, row, "canToggleAtWar") {
        Val::Bool(value) => value,
        _ => is_header,
    };
    let has_rep = !is_header || boolean_field(state, row, "isHeaderWithRep");
    [
        Val::Bool(boolean_field(state, row, "atWarWith")),
        Val::Bool(can_toggle_at_war),
        Val::Bool(is_header),
        Val::Bool(is_collapsed(state, row)),
        Val::Bool(has_rep),
        Val::Bool(is_watched),
        Val::Bool(boolean_field(state, row, "isChild")),
        Val::Num(number_or(state, row, "factionID", 0.0)),
        Val::Bool(boolean_field(state, row, "hasBonusRepGain")),
        Val::Bool(boolean_field(state, row, "canBeLFGBonus")),
    ]
}

/// The row in the first argument whose war flag can change. INFERRED: no header.
fn war_flag_row(state: &mut LuaState) -> LuaResult<Option<Val>> {
    let index = i32::from_stack(state, 1)?;
    let list = rebuild_faction_list(state);
    Ok(row_at(&list.rows, index)
        .filter(|&row| !is_header(state, row) && boolean_field(state, row, "canToggleAtWar")))
}

/// VERIFIED (clean room answer 116): a changed war flag fires `UNIT_FACTION` for the player
/// and not `UPDATE_FACTION`; a blocked change fires neither.
fn faction_toggle_at_war(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(row) = war_flag_row(state)? {
        let at_war = boolean_field(state, row, "atWarWith");
        table_set_static(state, row, "atWarWith", Val::Bool(!at_war));
        let player = create_string(state, "player");
        dispatch_event_now(state, "UNIT_FACTION", &[player])?;
    }
    Ok(0)
}

/// VERIFIED (clean room answer 124): the row needs a faction record and a reputation slot,
/// and a header must be the first one. INFERRED: the first header of the list is the first
/// one of the client's header table, and a faction row that names no slot has one.
fn is_movable(state: &mut LuaState, rows: &[Val], row: Val) -> bool {
    let slot = number_field(state, row, "reputationIndex");
    let has_slot = slot.map_or(!is_header(state, row), |slot| (0.0..=999.0).contains(&slot));
    if !has_slot || !has_record(state, row) {
        return false;
    }
    let first_header = rows.iter().copied().find(|&row| is_header(state, row));
    !is_header(state, row) || first_header == Some(row)
}

fn set_faction_active(state: &mut LuaState) -> LuaResult<u32> {
    move_faction(state, false)
}

fn set_faction_inactive(state: &mut LuaState) -> LuaResult<u32> {
    move_faction(state, true)
}

/// VERIFIED (clean room answer 124): an accepted row fires `UPDATE_FACTION` also when it
/// already has the state; the index limit is all rows. The native result for exactly one row
/// above all rows is UNKNOWN; here nothing happens.
fn move_faction(state: &mut LuaState, inactive: bool) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let rows = rebuild_faction_list(state).rows;
    if let Some(row) = row_at(&rows, index).filter(|&row| is_movable(state, &rows, row)) {
        table_set_static(state, row, "isInactive", Val::Bool(inactive));
        rebuild_faction_list(state);
        dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    }
    Ok(0)
}

/// INFERRED: the same index lookup as `GetFactionInfo`.
fn is_faction_inactive(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let list = rebuild_faction_list(state);
    let inactive =
        row_at(&list.rows, index).is_some_and(|row| boolean_field(state, row, "isInactive"));
    state.push(Val::Bool(inactive));
    Ok(1)
}

fn collapse_faction_header(state: &mut LuaState) -> LuaResult<u32> {
    set_faction_header_collapsed(state, true)
}

fn expand_faction_header(state: &mut LuaState) -> LuaResult<u32> {
    set_faction_header_collapsed(state, false)
}

/// VERIFIED (clean room answer 124): an index that is not a header means all headers.
fn set_faction_header_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let rows = rebuild_faction_list(state).rows;
    let header = row_at(&rows, index).filter(|&row| is_header(state, row));
    collapse_headers(state, &header.map_or(rows, |row| vec![row]), collapsed)
}

fn collapse_all_faction_headers(state: &mut LuaState) -> LuaResult<u32> {
    let rows = rebuild_faction_list(state).rows;
    collapse_headers(state, &rows, true)
}

fn expand_all_faction_headers(state: &mut LuaState) -> LuaResult<u32> {
    let rows = rebuild_faction_list(state).rows;
    collapse_headers(state, &rows, false)
}

/// Collapse or expand the headers in `rows`. VERIFIED (clean room answers 116 and 124) for
/// `CollapseFactionHeader` and `ExpandFactionHeader`: `UPDATE_FACTION` fires also without a
/// change. INFERRED for the two calls that name all headers.
fn collapse_headers(state: &mut LuaState, rows: &[Val], collapsed: bool) -> LuaResult<u32> {
    for &row in rows {
        if is_header(state, row) {
            table_set_static(state, row, "isCollapsed", Val::Bool(collapsed));
        }
    }
    rebuild_faction_list(state);
    dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    Ok(0)
}

/// The position of the first visible row with the stored faction ID, else 0. The reset state
/// stores ID 0, the ID of the "Other" header.
fn get_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let list = rebuild_faction_list(state);
    let reputation_state = reputation_state(state);
    let selected_id = number_or(state, reputation_state, "legacySelectedFactionID", 0.0);
    let position = list.rows[..list.visible_count]
        .iter()
        .position(|&row| number_or(state, row, "factionID", 0.0) == selected_id)
        .map_or(0, |offset| offset + 1);
    state.push(Val::Num(position as f64));
    Ok(1)
}

/// Store the faction ID of the row, also of a hidden row. An index outside all rows stores
/// ID 0. No event fires.
fn set_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_faction_index(state, "Usage: SetSelectedFaction(index)")?;
    let list = rebuild_faction_list(state);
    let selected_id = row_at(&list.rows, index)
        .and_then(|row| number_field(state, row, "factionID"))
        .unwrap_or(0.0);
    let reputation_state = reputation_state(state);
    table_set_static(
        state,
        reputation_state,
        "legacySelectedFactionID",
        Val::Num(selected_id),
    );
    Ok(0)
}

fn set_watched_faction_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let list = rebuild_faction_list(state);
    let row_count = list.rows.len() as i64;
    let reputation_slot = if index == 0 || i64::from(index) >= row_count + 2 {
        Some(NO_WATCHED_REPUTATION)
    } else {
        row_at(&list.rows, index)
            .and_then(|row| number_field(state, row, "reputationIndex"))
            .map(|slot| slot as i16)
    };

    if let Some(slot) = reputation_slot {
        borrow_state_mut(state)?.last_watched_reputation_slot_request = Some(slot);
    }
    Ok(0)
}
