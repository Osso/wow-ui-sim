//! Reputation list of the Wrath, Era and Anniversary character pane, over `SimState.factions`.
//!
//! The factions are a flat list: a header, then its factions. `is_child` marks a second
//! level: a header inside a header, or a faction inside such a header. Lua sees only the
//! rows that no collapsed header hides. Inactive factions have their own header at the end.

use super::reputation_placeholder_rows::{push_header_without_record, push_missing_row, push_row};
use crate::global_strings::get_global_string;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{FactionEntry, SimState};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("CollapseFactionHeader", collapse_faction_header),
    ("ExpandFactionHeader", expand_faction_header),
    ("FactionToggleAtWar", faction_toggle_at_war),
    ("GetFactionInfo", get_faction_info),
    ("GetNumFactions", get_num_factions),
    ("GetSelectedFaction", get_selected_faction),
    ("IsFactionInactive", is_faction_inactive),
    ("SetFactionActive", set_faction_active),
    ("SetFactionInactive", set_faction_inactive),
    ("SetSelectedFaction", set_selected_faction),
    ("SetWatchedFactionIndex", set_watched_faction_index),
];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    for &(name, function) in FUNCTIONS {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Row {
    /// Position in `SimState.factions`.
    Faction(usize),
    InactiveHeader,
}

fn visible_rows(sim: &SimState) -> Vec<Row> {
    let inactive = &sim.wrath_legacy.inactive_factions;
    let mut rows = Vec::new();
    let mut inactive_rows = Vec::new();
    let mut header_collapsed = false;
    let mut child_header_collapsed = false;
    for (position, faction) in sim.factions.iter().enumerate() {
        if inactive.contains(&faction.faction_id) {
            inactive_rows.push(Row::Faction(position));
            continue;
        }
        let hidden = match (faction.is_header, faction.is_child) {
            (true, false) => false,
            (_, false) | (true, true) => header_collapsed,
            (false, true) => header_collapsed || child_header_collapsed,
        };
        match (faction.is_header, faction.is_child) {
            (true, false) => header_collapsed = faction.is_collapsed,
            (true, true) => child_header_collapsed = faction.is_collapsed,
            _ => {}
        }
        if !hidden {
            rows.push(Row::Faction(position));
        }
    }
    if !inactive_rows.is_empty() {
        rows.push(Row::InactiveHeader);
        if !sim.wrath_legacy.inactive_header_collapsed {
            rows.append(&mut inactive_rows);
        }
    }
    rows
}

fn row_argument(state: &LuaState) -> LuaResult<Option<Row>> {
    let Val::Num(index) = stack_val(state, 1) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let position = (index as usize).checked_sub(1);
    Ok(position.and_then(|position| visible_rows(&sim).get(position).copied()))
}

/// Change the faction of the row in the first argument, then refresh the frames.
fn change_faction(
    state: &mut LuaState,
    change: impl FnOnce(&mut SimState, usize),
) -> LuaResult<u32> {
    if let Some(Row::Faction(position)) = row_argument(state)? {
        change(&mut *borrow_state_mut(state)?, position);
        dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    }
    Ok(0)
}

fn get_num_factions(state: &mut LuaState) -> LuaResult<u32> {
    let count = visible_rows(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `name, description, standingID, barMin, barMax, barValue, atWarWith, canToggleAtWar,
/// isHeader, isCollapsed, hasRep, isWatched, isChild`. The Vanilla pane also reads
/// `factionID, hasBonusRepGain, canBeLFGBonus`.
///
/// INFERRED from Mists: an index outside the list reads faction ID 0, the "Other" header,
/// if the list has it.
fn get_faction_info(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Num(_)) {
        return Err(runtime_error("Usage: GetFactionInfo(index)"));
    }
    let row = row_argument(state)?;
    let faction = {
        let sim = borrow_state(state)?;
        match row {
            Some(Row::Faction(position)) => Some(sim.factions[position].clone()),
            Some(Row::InactiveHeader) => Some(inactive_header(&sim)),
            None => sim
                .factions
                .iter()
                .find(|row| is_other_header(row))
                .cloned(),
        }
    };
    match faction {
        None => Ok(push_missing_row(state)),
        Some(faction) if has_no_record(&faction) => {
            let name = create_string(state, &faction.name);
            Ok(push_header_without_record(
                state,
                name,
                faction.is_collapsed,
            ))
        }
        Some(faction) => Ok(push_recorded_faction(state, &faction)),
    }
}

fn has_no_record(faction: &FactionEntry) -> bool {
    faction.is_header && faction.faction_id == 0
}

fn is_other_header(faction: &FactionEntry) -> bool {
    has_no_record(faction) && Some(faction.name.as_str()) == get_global_string("FACTION_OTHER")
}

fn push_recorded_faction(state: &mut LuaState, faction: &FactionEntry) -> u32 {
    let mut row = vec![
        create_string(state, &faction.name),
        create_string(state, &faction.description),
        Val::Num(f64::from(faction.standing)),
    ];
    row.extend([faction.bottom, faction.top, faction.earned].map(|value| Val::Num(value as f64)));
    row.extend(
        [
            faction.at_war,
            faction.can_toggle_at_war,
            faction.is_header,
            faction.is_collapsed,
            faction.has_rep,
            faction.is_watched,
            faction.is_child,
        ]
        .map(Val::Bool),
    );
    if !cfg!(feature = "client-wrath") {
        row.extend([
            Val::Num(f64::from(faction.faction_id)),
            Val::Bool(faction.has_bonus_rep_gain),
            Val::Bool(faction.can_be_lfg_bonus),
        ]);
    }
    push_row(state, &row)
}

/// The "Inactive" header has no faction record: standing 1 and an empty bar.
/// VERIFIED on Mists 5.5.4 (clean room request 102), INFERRED on Wrath.
const INACTIVE_HEADER_STANDING: i32 = 1;

fn inactive_header(sim: &SimState) -> FactionEntry {
    FactionEntry {
        name: get_global_string("FACTION_INACTIVE")
            .expect("classic global string")
            .into(),
        standing: INACTIVE_HEADER_STANDING,
        is_header: true,
        is_collapsed: sim.wrath_legacy.inactive_header_collapsed,
        ..FactionEntry::default()
    }
}

fn collapse_faction_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}

fn expand_faction_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let Some(row) = row_argument(state)? else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        match row {
            Row::Faction(position) => sim.factions[position].is_collapsed = collapsed,
            Row::InactiveHeader => sim.wrath_legacy.inactive_header_collapsed = collapsed,
        }
    }
    dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    Ok(0)
}

/// The selection stays on its faction when a header opens or closes.
fn get_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let index = {
        let sim = borrow_state(state)?;
        let position = (sim.selected_faction_index as usize).checked_sub(1);
        position
            .and_then(|position| {
                let rows = visible_rows(&sim);
                rows.iter().position(|&row| row == Row::Faction(position))
            })
            .map_or(0, |index| index + 1)
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

/// INFERRED from Mists: an index outside the list clears the selection. No event fires.
fn set_selected_faction(state: &mut LuaState) -> LuaResult<u32> {
    let selected = match row_argument(state)? {
        Some(Row::Faction(position)) => position as i32 + 1,
        _ => 0,
    };
    borrow_state_mut(state)?.selected_faction_index = selected;
    Ok(0)
}

fn faction_toggle_at_war(state: &mut LuaState) -> LuaResult<u32> {
    change_faction(state, |sim, position| {
        let faction = &mut sim.factions[position];
        if faction.can_toggle_at_war {
            faction.at_war = !faction.at_war;
        }
    })
}

fn is_faction_inactive(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state)?;
    let inactive = {
        let sim = borrow_state(state)?;
        matches!(row, Some(Row::Faction(position)) if sim
            .wrath_legacy
            .inactive_factions
            .contains(&sim.factions[position].faction_id))
    };
    state.push(Val::Bool(inactive));
    Ok(1)
}

fn set_faction_inactive(state: &mut LuaState) -> LuaResult<u32> {
    change_faction(state, |sim, position| {
        let faction = &sim.factions[position];
        if !faction.is_header {
            let id = faction.faction_id;
            sim.wrath_legacy.inactive_factions.insert(id);
        }
    })
}

fn set_faction_active(state: &mut LuaState) -> LuaResult<u32> {
    change_faction(state, |sim, position| {
        let id = sim.factions[position].faction_id;
        sim.wrath_legacy.inactive_factions.remove(&id);
    })
}

/// The setter only sends a request for another faction, and returns nothing. Index 0, an index
/// outside the list and a header without reputation clear the watch. INFERRED from Mists 5.5.4
/// (clean room answer 175); the next timer pass stands for the change by the server.
fn set_watched_faction_index(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Num(_)) {
        return Err(runtime_error("Usage: SetWatchedFactionIndex(index)"));
    }
    let row = row_argument(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let requested = match row {
            Some(Row::Faction(position)) => watchable_faction_id(&sim.factions[position]),
            _ => NO_FACTION,
        };
        if requested == watched_faction_id(&sim) {
            return Ok(0);
        }
        sim.watched_faction_requests.push_back(requested);
    }
    defer_rust_event(state, change_watched_faction, "UPDATE_FACTION")?;
    Ok(0)
}

/// The answer to the oldest request. An equal faction is no change and fires no event.
fn change_watched_faction(state: &mut LuaState) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(requested) = sim.watched_faction_requests.pop_front() else {
            return Ok(0);
        };
        let changed = requested != watched_faction_id(&sim);
        watch_faction(&mut sim, requested);
        changed
    };
    if changed {
        dispatch_event_now(state, "UPDATE_FACTION", &[])?;
    }
    Ok(0)
}

/// The faction ID that stands for no faction.
const NO_FACTION: i32 = 0;

fn watchable_faction_id(faction: &FactionEntry) -> i32 {
    if faction.is_header && !faction.has_rep {
        NO_FACTION
    } else {
        faction.faction_id as i32
    }
}

fn watched_faction_id(sim: &SimState) -> i32 {
    let watched = sim.factions.iter().find(|faction| faction.is_watched);
    watched.map_or(NO_FACTION, |faction| faction.faction_id as i32)
}

fn watch_faction(sim: &mut SimState, requested: i32) {
    let position = sim
        .factions
        .iter()
        .position(|faction| requested != NO_FACTION && faction.faction_id as i32 == requested);
    for (index, faction) in sim.factions.iter_mut().enumerate() {
        faction.is_watched = Some(index) == position;
    }
    sim.watched_faction_index = position.map_or(0, |position| position as i32 + 1);
}
