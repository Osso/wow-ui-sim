//! Mists reputation list of the legacy globals, over `SimState.reputation`.
use crate::c_api::reputation_model::{ReputationFaction, ReputationModel};
use crate::global_strings::get_global_string;
use crate::lua_api::frame::methods::methods_helpers::numeric_f64;
use crate::lua_api::globals::real::reputation_placeholder_rows::{
    push_header_without_record, push_missing_row, push_row,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;
use std::cmp::Ordering;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("FactionToggleAtWar", faction_toggle_at_war),
    ("IsFactionInactive", is_faction_inactive),
    ("SetFactionActive", set_faction_active),
    ("SetFactionInactive", set_faction_inactive),
    ("GetNumFactions", get_num_factions),
    ("GetFactionInfo", get_faction_info),
    ("GetFactionInfoByID", get_faction_info_by_id),
    ("CollapseFactionHeader", collapse_faction_header),
    ("ExpandFactionHeader", expand_faction_header),
    ("CollapseAllFactionHeaders", collapse_all_faction_headers),
    ("ExpandAllFactionHeaders", expand_all_faction_headers),
    ("GetSelectedFaction", get_selected_faction),
    ("SetSelectedFaction", set_selected_faction),
    ("SetWatchedFactionIndex", set_watched_faction_index),
];

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    for &(name, function) in FUNCTIONS {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// The watched reputation index of a player that watches nothing (INFERRED server value).
const NO_WATCHED_REPUTATION: i16 = -1;

#[derive(Clone, Copy, PartialEq)]
enum Row {
    /// Position in `ReputationModel::factions`.
    Faction(usize),
    /// The header of the inactive factions. It is in the list while a faction is inactive.
    Inactive,
}

/// A header and the positions of its factions.
struct ReputationGroup {
    header: usize,
    members: Vec<usize>,
}

/// The visible rows, then the rows of the collapsed headers.
struct ReputationList {
    rows: Vec<Row>,
    visible_count: usize,
}

impl ReputationList {
    /// A supplied header owns the factions that follow it in the model.
    fn read(model: &ReputationModel) -> Self {
        let factions = &model.factions;
        let (inactive, active): (Vec<_>, Vec<_>) =
            (0..factions.len()).partition(|&i| !factions[i].is_header && factions[i].is_inactive);
        let (leading, groups) = assign_groups(factions, active);
        let mut visible: Vec<_> = leading.into_iter().map(Row::Faction).collect();
        // Native cross-group hidden order is undefined; this is storage order only.
        let mut hidden = Vec::new();
        let mut add = |header, collapsed: bool, members| {
            visible.push(header);
            let rows = if collapsed { &mut hidden } else { &mut visible };
            rows.extend(sorted_members(factions, members).map(Row::Faction));
        };
        for group in groups {
            let collapsed = factions[group.header].is_collapsed;
            add(Row::Faction(group.header), collapsed, group.members);
        }
        // INFERRED: the Inactive header is the last header, as on the other classic clients.
        if !inactive.is_empty() {
            add(Row::Inactive, model.inactive_header_collapsed, inactive);
        }

        let visible_count = visible.len();
        visible.extend(hidden);
        Self {
            rows: visible,
            visible_count,
        }
    }

    /// The row of a one-based index. The limit is all rows, not the visible ones.
    fn row(&self, index: i32) -> Option<Row> {
        let offset = usize::try_from(index.checked_sub(1)?).ok()?;
        self.rows.get(offset).copied()
    }

    /// The position in the model of the faction or header with a one-based index.
    fn position(&self, index: i32) -> Option<usize> {
        match self.row(index)? {
            Row::Faction(position) => Some(position),
            Row::Inactive => None,
        }
    }
}

/// The factions before the first header, and the sorted groups.
fn assign_groups(
    factions: &[ReputationFaction],
    positions: Vec<usize>,
) -> (Vec<usize>, Vec<ReputationGroup>) {
    let mut leading = Vec::new();
    let mut groups: Vec<ReputationGroup> = Vec::new();
    for position in positions {
        if factions[position].is_header {
            groups.push(ReputationGroup {
                header: position,
                members: Vec::new(),
            });
        } else if let Some(group) = groups.last_mut() {
            group.members.push(position);
        } else {
            leading.push(position);
        }
    }
    groups.sort_unstable_by(|left, right| {
        compare_headers(&factions[left.header], &factions[right.header])
    });
    (leading, groups)
}

/// The native numeric field is sorted descending; that it is Expansion is INFERRED.
fn compare_headers(left: &ReputationFaction, right: &ReputationFaction) -> Ordering {
    right
        .is_special_header
        .cmp(&left.is_special_header)
        .then_with(|| right.header_sort_value.cmp(&left.header_sort_value))
        .then_with(|| left.name.cmp(&right.name))
        .then_with(|| has_record(right).cmp(&has_record(left)))
}

/// Faction records by name, then the rows without a record.
fn sorted_members(
    factions: &[ReputationFaction],
    members: Vec<usize>,
) -> impl Iterator<Item = usize> {
    let (mut named, missing): (Vec<_>, Vec<_>) = members
        .into_iter()
        .partition(|&i| has_record(&factions[i]) && factions[i].name.is_some());
    named.sort_unstable_by(|&left, &right| factions[left].name.cmp(&factions[right].name));
    named.into_iter().chain(missing)
}

/// A nonzero scenario faction ID marks a record-backed row (INFERRED mapping).
fn has_record(row: &ReputationFaction) -> bool {
    row.faction_id != 0
}

fn row_data(model: &ReputationModel, row: Row) -> ReputationFaction {
    match row {
        Row::Faction(position) => model.factions[position].clone(),
        Row::Inactive => ReputationFaction {
            name: get_global_string("FACTION_INACTIVE").map(str::to_owned),
            is_header: true,
            is_collapsed: model.inactive_header_collapsed,
            ..ReputationFaction::default()
        },
    }
}

fn get_num_factions(state: &mut LuaState) -> LuaResult<u32> {
    let count = ReputationList::read(&borrow_state(state)?.reputation).visible_count;
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// An index or an ID: a number or a numeric string; the fraction is cut.
fn read_faction_number(state: &LuaState, usage: &str) -> LuaResult<i32> {
    numeric_f64(state, stack_val(state, 1))
        .map(|index| index as i32)
        .ok_or_else(|| plain_usage_error(state, usage))
}

/// The index limit is all rows, thus an index above `GetNumFactions` gives a hidden row. An
/// index outside all rows reads faction ID 0: the "Other" header, if the list has it. The
/// native result for exactly one row above all rows is UNKNOWN.
fn get_faction_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_faction_number(state, "Usage: GetFactionInfo(index)")?;
    let (row, watched_index) = {
        let sim = borrow_state(state)?;
        let model = &sim.reputation;
        let row = ReputationList::read(model)
            .row(index)
            .map(|row| row_data(model, row))
            .or_else(|| model.factions.iter().find(|row| is_other(row)).cloned());
        (row, watched_index(sim.watched_reputation_slot))
    };
    Ok(match row {
        None => push_missing_row(state),
        Some(row) if is_header_without_record(&row) => {
            let name = optional_string(state, row.name.as_deref());
            push_header_without_record(state, name, row.is_collapsed)
        }
        Some(row) => {
            let is_watched = is_watched(&row, watched_index);
            push_faction_info(state, &row, is_watched)
        }
    })
}

/// VERIFIED (clean room answer 175): the client has the global, and it uses the result builder
/// of `GetFactionInfo`. INFERRED: no result for a faction that is not in the list.
fn get_faction_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_faction_number(state, "Usage: GetFactionInfoByID(factionID)")?;
    let (row, watched_index) = {
        let sim = borrow_state(state)?;
        let mut rows = sim.reputation.factions.iter();
        let row = rows.find(|row| has_record(row) && row.faction_id == id);
        (row.cloned(), watched_index(sim.watched_reputation_slot))
    };
    Ok(row.map_or(0, |row| {
        let is_watched = is_watched(&row, watched_index);
        push_faction_info(state, &row, is_watched)
    }))
}

/// Index -1 also matches: it has no guard.
fn is_watched(row: &ReputationFaction, watched_index: i16) -> bool {
    row.reputation_index == Some(i32::from(watched_index))
}

fn watched_index(slot: Option<i16>) -> i16 {
    slot.unwrap_or(NO_WATCHED_REPUTATION)
}

fn is_header_without_record(row: &ReputationFaction) -> bool {
    row.is_header && !has_record(row)
}

fn is_other(row: &ReputationFaction) -> bool {
    is_header_without_record(row) && row.name.as_deref() == get_global_string("FACTION_OTHER")
}

fn optional_string(state: &mut LuaState, text: Option<&str>) -> Val {
    text.map_or(Val::Nil, |text| create_string(state, text))
}

fn push_faction_info(state: &mut LuaState, row: &ReputationFaction, is_watched: bool) -> u32 {
    let name = optional_string(state, row.name.as_deref());
    let description = create_string(state, row.description.as_deref().unwrap_or(""));
    let mut values = vec![name, description];
    values.extend(standing_values(row).map(|value| Val::Num(f64::from(value))));
    values.extend(row_flags(row, is_watched));
    push_row(state, &values)
}

/// `standingID, barMin, barMax, barValue`. A record without reputation is neutral with 0
/// of 3000.
fn standing_values(row: &ReputationFaction) -> [i32; 4] {
    if row.is_header && !row.is_header_with_rep {
        return [4, 0, 3000, 0];
    }
    [row.reaction, row.bottom, row.top, row.standing]
}

/// Results 7 to 16. INFERRED: the names of the last two booleans.
fn row_flags(row: &ReputationFaction, is_watched: bool) -> [Val; 10] {
    // A header record without a reputation slot has no flag that prevents war.
    let is_plain_header = row.is_header && row.reputation_index.is_none();
    [
        Val::Bool(row.at_war),
        Val::Bool(row.can_toggle_at_war || is_plain_header),
        Val::Bool(row.is_header),
        Val::Bool(row.is_collapsed),
        Val::Bool(!row.is_header || row.is_header_with_rep),
        Val::Bool(is_watched),
        Val::Bool(row.is_child),
        Val::Num(f64::from(row.faction_id)),
        Val::Bool(row.has_bonus_rep_gain),
        Val::Bool(row.can_be_lfg_bonus),
    ]
}

/// VERIFIED (clean room answer 116): a changed war flag fires `UNIT_FACTION` for the player
/// and not `UPDATE_FACTION`; a blocked change fires neither. INFERRED: a header is blocked.
fn faction_toggle_at_war(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let changed = {
        let model = &mut borrow_state_mut(state)?.reputation;
        let position = ReputationList::read(model)
            .position(index)
            .filter(|&position| {
                let row = &model.factions[position];
                !row.is_header && row.can_toggle_at_war
            });
        if let Some(position) = position {
            let row = &mut model.factions[position];
            row.at_war = !row.at_war;
        }
        position.is_some()
    };
    if changed {
        let player = create_string(state, "player");
        dispatch_event_now(state, "UNIT_FACTION", &[player])?;
    }
    Ok(0)
}

/// VERIFIED (clean room answer 124): the row needs a faction record and a reputation slot,
/// and a header must be the first one. INFERRED: the first header of the list is the first
/// one of the client's header table, and a faction row that names no slot has one.
fn is_movable(model: &ReputationModel, list: &ReputationList, position: usize) -> bool {
    let row = &model.factions[position];
    let has_slot = row
        .reputation_index
        .map_or(!row.is_header, |slot| (0..=999).contains(&slot));
    if !has_slot || !has_record(row) {
        return false;
    }
    let is_header = |&row: &Row| row_data(model, row).is_header;
    !row.is_header || list.rows.iter().copied().find(is_header) == Some(Row::Faction(position))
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
    let moved = {
        let model = &mut borrow_state_mut(state)?.reputation;
        let list = ReputationList::read(model);
        let position = list
            .position(index)
            .filter(|&position| is_movable(model, &list, position));
        if let Some(position) = position {
            model.factions[position].is_inactive = inactive;
        }
        position.is_some()
    };
    if moved {
        dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    }
    Ok(0)
}

/// INFERRED: the same index lookup as `GetFactionInfo`.
fn is_faction_inactive(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let inactive = {
        let model = &borrow_state(state)?.reputation;
        ReputationList::read(model)
            .position(index)
            .is_some_and(|position| model.factions[position].is_inactive)
    };
    state.push(Val::Bool(inactive));
    Ok(1)
}

fn collapse_faction_header(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    collapse_headers(state, index, true)
}

fn expand_faction_header(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    collapse_headers(state, index, false)
}

/// No row has this index.
const ALL_HEADERS: i32 = 0;

fn collapse_all_faction_headers(state: &mut LuaState) -> LuaResult<u32> {
    collapse_headers(state, ALL_HEADERS, true)
}

fn expand_all_faction_headers(state: &mut LuaState) -> LuaResult<u32> {
    collapse_headers(state, ALL_HEADERS, false)
}

/// VERIFIED (clean room answers 116 and 124): an index that is not a header means all
/// headers, and `UPDATE_FACTION` fires before the call returns, also without a change.
/// INFERRED for the two calls that name all headers.
fn collapse_headers(state: &mut LuaState, index: i32, collapsed: bool) -> LuaResult<u32> {
    {
        let model = &mut borrow_state_mut(state)?.reputation;
        let list = ReputationList::read(model);
        let header = list
            .row(index)
            .filter(|&row| row_data(model, row).is_header);
        for row in header.map_or(list.rows, |row| vec![row]) {
            match row {
                Row::Inactive => model.inactive_header_collapsed = collapsed,
                Row::Faction(position) if model.factions[position].is_header => {
                    model.factions[position].is_collapsed = collapsed;
                }
                Row::Faction(_) => {}
            }
        }
    }
    dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    Ok(0)
}

/// The position of the first visible row with the stored faction ID, else 0. The reset state
/// stores ID 0, the ID of the "Other" header.
fn get_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let position = {
        let model = &borrow_state(state)?.reputation;
        let list = ReputationList::read(model);
        let selected_id = model.selected_faction_id.unwrap_or(0);
        list.rows[..list.visible_count]
            .iter()
            .position(|&row| row_data(model, row).faction_id == selected_id)
            .map_or(0, |offset| offset + 1)
    };
    state.push(Val::Num(position as f64));
    Ok(1)
}

/// Store the faction ID of the row, also of a hidden row. An index outside all rows stores
/// ID 0. No event fires.
fn set_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_faction_number(state, "Usage: SetSelectedFaction(index)")?;
    let model = &mut borrow_state_mut(state)?.reputation;
    let row = ReputationList::read(model).row(index);
    model.selected_faction_id = row.map(|row| row_data(model, row).faction_id);
    Ok(0)
}

/// VERIFIED (clean room answer 175): the setter only sends a request for another slot. The
/// changed player field fires `UPDATE_FACTION` later, and the setter returns nothing.
/// INFERRED: the server supplies the change; the next timer pass stands for it.
fn set_watched_faction_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_faction_number(state, "Usage: SetWatchedFactionIndex(index)")?;
    {
        let mut sim = borrow_state_mut(state)?;
        let requested = requested_slot(&sim.reputation, index);
        let watched = watched_index(sim.watched_reputation_slot);
        let Some(slot) = requested.filter(|&slot| slot != watched) else {
            return Ok(0);
        };
        sim.watched_faction_requests.push_back(slot.into());
    }
    defer_rust_event(state, change_watched_faction, "UPDATE_FACTION")?;
    Ok(0)
}

/// The answer to the oldest request. An equal slot is no change and fires no event.
fn change_watched_faction(state: &mut LuaState) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(request) = sim.watched_faction_requests.pop_front() else {
            return Ok(0);
        };
        let slot = request as i16;
        let previous = sim.watched_reputation_slot.replace(slot);
        watched_index(previous) != slot
    };
    if changed {
        dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    }
    Ok(0)
}

/// A row without a reputation slot and an index outside the list clear the watch. The native
/// result for exactly one row above all rows is UNKNOWN: no request.
fn requested_slot(model: &ReputationModel, index: i32) -> Option<i16> {
    let list = ReputationList::read(model);
    if i64::from(index) == list.rows.len() as i64 + 1 {
        return None;
    }
    let slot = list
        .position(index)
        .and_then(|position| model.factions[position].reputation_index);
    Some(slot.map_or(NO_WATCHED_REPUTATION, |slot| slot as i16))
}
