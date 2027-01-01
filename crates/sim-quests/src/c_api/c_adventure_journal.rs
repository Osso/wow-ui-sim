//! The suggestions of the adventure journal. Contract: `docs/specs/adventure-journal.md`.

use sim_base::c_api::c_adventure_journal::PLACES;
use sim_base::c_api::c_adventure_journal::ROWS;
use sim_base::c_api::c_adventure_journal::Row;
use sim_base::c_api::c_adventure_journal::ZONE;
mod reward;
use crate::global_strings::get_global_string;
use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::encounter_journal::journal_instance_for_map;
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::utility_system_spell::wipe_table;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_api::state_types::LfdDungeonInfo;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::HashSet;

/// Bits of `AdventureJournal.Flags`. The use of bit 1 is UNKNOWN; no row has bit 8 (done after a click).
const SHOWS_LEVEL_RANGE: u32 = 2;
const HIDES_DIFFICULTY: u32 = 4;

const SPECIAL_BATTLEGROUND: u32 = 1033;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_AdventureJournal")?;
    let functions: [(&str, rilua::RustFn); 8] = [
        ("CanBeShown", can_be_shown),
        ("UpdateSuggestions", update_suggestions),
        ("GetPrimaryOffset", get_primary_offset),
        ("SetPrimaryOffset", set_primary_offset),
        ("GetNumAvailableSuggestions", get_num_suggestions),
        ("GetSuggestions", get_suggestions),
        ("GetReward", get_reward),
        ("ActivateEntry", activate_entry),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetAdventureJournalCanBeShown", set_can_be_shown)?
        .set_function("SetAdventureJournalSuggestions", set_suggestions)?
        .set_function("SetAdventureJournalMetConditions", set_met_conditions)
}

fn set_can_be_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)
        .map_err(|_| runtime_error("A_Admin.SetAdventureJournalCanBeShown: expected a boolean"))?;
    borrow_state_mut(state)?.adventure_journal.can_be_shown = shown;
    Ok(0)
}

/// `A_Admin.SetAdventureJournalSuggestions(id, ...)`: the list of the server, rows of `AdventureJournal`.
fn set_suggestions(state: &mut LuaState) -> LuaResult<u32> {
    let mut ids = Vec::new();
    for index in 1..=(state.top - state.base) as i32 {
        let id = u32::from_stack(state, index)?;
        if !ROWS.contains_key(&id) {
            return Err(runtime_error(format!(
                "A_Admin.SetAdventureJournalSuggestions: unknown suggestion {id}"
            )));
        }
        ids.push(id);
    }
    let mut sim = borrow_state_mut(state)?;
    let at_max_level = sim.player_xp.is_max_level;
    let notices = sim.adventure_journal.receive_list(ids, at_max_level);
    drop(sim);
    for has_notice in notices {
        refresh_display(state, has_notice)?;
    }
    Ok(0)
}

/// `A_Admin.SetAdventureJournalMetConditions(id, ...)`: the `PlayerCondition` IDs of reward items that the player meets.
fn set_met_conditions(state: &mut LuaState) -> LuaResult<u32> {
    let count = (state.top - state.base) as i32;
    let ids: LuaResult<HashSet<u32>> = (1..=count)
        .map(|index| u32::from_stack(state, index))
        .collect();
    borrow_state_mut(state)?.adventure_journal.met_conditions = ids?;
    Ok(0)
}

fn refresh_display(state: &mut LuaState, has_notice: bool) -> LuaResult<u32> {
    dispatch_event_now(state, "AJ_REFRESH_DISPLAY", &[Val::Bool(has_notice)])?;
    Ok(0)
}

fn can_be_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.adventure_journal.can_be_shown;
    state.push(Val::Bool(shown));
    Ok(1)
}

/// Asks the server; the function itself sends no event. The list of the model is always up to date.
fn update_suggestions(state: &mut LuaState) -> LuaResult<u32> {
    let level_up = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    borrow_state_mut(state)?
        .adventure_journal
        .asked_for_new_level = level_up;
    Ok(0)
}

fn get_primary_offset(state: &mut LuaState) -> LuaResult<u32> {
    let offset = borrow_state(state)?.adventure_journal.primary_offset;
    state.push(Val::Num(offset as f64));
    Ok(1)
}

/// The stock arrows only set the offset, so the page is drawn again by the event.
fn set_primary_offset(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_AdventureJournal.SetPrimaryOffset( offset )";
    let number = usage_integer(state, usage)?;
    let mut sim = borrow_state_mut(state)?;
    let journal = &mut sim.adventure_journal;
    let offset = usize::try_from(number)
        .ok()
        .filter(|offset| *offset < journal.available())
        .ok_or_else(|| {
            runtime_error(format!(
                "C_AdventureJournal.SetPrimaryOffset() invalid offset({number})"
            ))
        })?;
    let old = std::mem::replace(&mut journal.primary_offset, offset);
    drop(sim);
    if old == offset {
        return Ok(0);
    }
    refresh_display(state, false)
}

fn get_num_suggestions(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.adventure_journal.available();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// Fills the table of the caller, or a new one.
fn get_suggestions(state: &mut LuaState) -> LuaResult<u32> {
    let output = match stack_val(state, 1) {
        Val::Table(table) => table,
        _ => match create_table(state) {
            Val::Table(table) => table,
            _ => return Err(runtime_error("no table for the suggestions")),
        },
    };
    wipe_table(state, output)?;
    for place in 1..=PLACES {
        let found = borrow_state(state)?.adventure_journal.at_place(place);
        if let Some((_, row)) = found {
            let value = suggestion_table(state, row)?;
            table_set_num(state, output, place as f64, value);
        }
    }
    Ok(1)
}

struct Texts {
    description: String,
    button: Option<&'static str>,
}

/// A zone whose quest the player has, or has done, asks the player to go on.
fn shown_texts(sim: &SimState, row: &Row) -> Texts {
    if row.kind != ZONE || row.quest_id == 0 || !knows_quest(sim, row.quest_id) {
        return Texts {
            description: row.description.clone(),
            button: (row.action != 0).then_some(row.button_text),
        };
    }
    let description = if row.continue_text.is_empty() {
        let pattern = get_global_string("AJ_ZONE_CONTINUE").unwrap_or_default();
        pattern.replace("%s", row.title)
    } else {
        row.continue_text.replace("\\n", "\n")
    };
    Texts {
        description,
        button: get_global_string("AJ_ZONE_CONTINUE_BUTTON_TEXT"),
    }
}

/// INFERRED: the two tests of the client are "completed" and "in the quest log".
fn knows_quest(sim: &SimState, quest_id: u32) -> bool {
    let quest_id = quest_id as i32;
    let log = &sim.quest_log_entries;
    log.completed_quest_ids.contains(&quest_id)
        || log.entries.iter().any(|entry| entry.quest_id == quest_id)
}

fn dungeon_of<'a>(sim: &'a SimState, row: &Row) -> Option<&'a LfdDungeonInfo> {
    let id = row.lfg_dungeon_id as i32;
    let mut dungeons = sim.lfd_dungeons.iter();
    dungeons.find(|dungeon| id != 0 && dungeon.dungeon_id == id)
}

fn suggestion_table(state: &mut LuaState, row: &Row) -> LuaResult<Val> {
    let table = create_table(state);
    let sim = borrow_state(state)?;
    let texts = shown_texts(&sim, row);
    let dungeon = dungeon_of(&sim, row).cloned();
    drop(sim);
    let strings = [
        ("title", Some(row.title)),
        ("description", Some(texts.description.as_str())),
        ("buttonText", texts.button),
    ];
    for (key, text) in strings {
        if let Some(text) = text {
            let text = create_string(state, text);
            table_set_static(state, table, key, text);
        }
    }
    if row.icon != 0 {
        table_set_static(state, table, "iconPath", Val::Num(f64::from(row.icon)));
    }
    if let Some(dungeon) = dungeon {
        set_dungeon_fields(state, table, row, &dungeon);
    }
    Ok(table)
}

/// UNKNOWN: two fields of the dungeon, both not 0, hide the difficulty also without the flag.
fn set_dungeon_fields(state: &mut LuaState, table: Val, row: &Row, dungeon: &LfdDungeonInfo) {
    let hides_difficulty = row.flags & HIDES_DIFFICULTY != 0;
    let expansion = f64::from(dungeon.expansion_level + 1);
    for (key, value) in [
        ("difficultyID", Val::Num(f64::from(dungeon.difficulty))),
        ("hideDifficulty", Val::Bool(hides_difficulty)),
        ("isRandomDungeon", Val::Bool(dungeon.is_random)),
        ("expansionLevel", Val::Num(expansion)),
    ] {
        table_set_static(state, table, key, value);
    }
    if let Some(instance) = journal_instance_for_map(dungeon.map_id) {
        table_set_static(state, table, "ej_instanceID", Val::Num(instance.into()));
    }
}

/// The suggestion at the place in argument 1.
fn entry_at_argument(state: &LuaState, usage: &str) -> LuaResult<Option<(u32, &'static Row)>> {
    let place = usize::try_from(usage_integer(state, usage)?).unwrap_or(0);
    if !(1..=PLACES).contains(&place) {
        return Err(runtime_error("Invalid adventure journal index."));
    }
    Ok(borrow_state(state)?.adventure_journal.at_place(place))
}

fn get_reward(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_AdventureJournal.GetReward( index )";
    let Some((id, row)) = entry_at_argument(state, usage)? else {
        return Ok(0);
    };
    let Some(reward) = reward::reward_table(state, id, row)? else {
        return Ok(0);
    };
    state.push(reward);
    Ok(1)
}

/// The button of a card.
fn activate_entry(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_AdventureJournal.ActivateEntry( index )";
    let Some((_, row)) = entry_at_argument(state, usage)? else {
        return Ok(0);
    };
    let Some((event, arguments)) = action_event(&*borrow_state(state)?, row) else {
        return Ok(0);
    };
    let arguments: Vec<Val> = arguments
        .into_iter()
        .map(|id| Val::Num(f64::from(id)))
        .collect();
    dispatch_event_now(state, event, &arguments)?;
    Ok(0)
}

/// The event of a `ButtonActionType`. A quest that the player does not have is a request to the server instead; its
/// result is UNKNOWN.
fn action_event(sim: &SimState, row: &Row) -> Option<(&'static str, Vec<u32>)> {
    Some(match row.action {
        1 => ("AJ_DUNGEON_ACTION", vec![row.lfg_dungeon_id]),
        2 => ("AJ_RAID_ACTION", vec![row.lfg_dungeon_id]),
        3 if knows_quest(sim, row.quest_id) => {
            ("AJ_QUEST_LOG_OPEN", vec![row.quest_id, row.ui_map_id])
        }
        4 if row.battle_master_list_id == SPECIAL_BATTLEGROUND => {
            ("AJ_PVP_SPECIAL_BG_ACTION", vec![])
        }
        4 => ("AJ_PVP_ACTION", vec![row.battle_master_list_id]),
        5 => ("AJ_PVP_SKIRMISH_ACTION", vec![]),
        6 => ("AJ_PVE_LFG_ACTION", vec![]),
        7 => ("AJ_PVP_LFG_ACTION", vec![]),
        8 => ("AJ_PVP_RBG_ACTION", vec![]),
        9 => ("AJ_OPEN_COLLECTIONS_ACTION", vec![]),
        10 => ("AJ_PVP_TRAINING_GROUNDS_ACTION", vec![]),
        _ => return None,
    })
}
