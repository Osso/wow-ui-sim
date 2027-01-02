//! Quest, treasure and archaeology globals that no stock file of Retail, PTR and Forever calls.
//! Evidence: clean-room answer 651g, see `docs/specs/documented-client-functions.md`.

use super::SurfaceFn;
use crate::c_api::helpers::{argument_table, checked, push_false, usage_number};
use crate::lua_api::globals::real::quest_giver::open_quest_id;
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::sim_substates::{GossipQuestRow, GossipState};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

/// `Enum.QuestFrequency`.
const DAILY: i32 = 1;
const WEEKLY: i32 = 2;

pub const GLOBALS: &[(&str, SurfaceFn)] = &[
    ("GetActiveLevel", active_level),
    ("GetAvailableLevel", available_level),
    ("IsAvailableQuestTrivial", available_is_trivial),
    ("QuestGetAutoLaunched", auto_launched),
    ("QuestIsDaily", is_daily),
    ("QuestIsWeekly", is_weekly),
    ("GetNumQuestLogTasks", count_tasks),
    // The quest data has no expansion, breadcrumb, story or turn-in portrait and no skill reward.
    ("GetQuestExpansion", quest_expansion),
    ("IsBreadcrumbQuest", is_breadcrumb),
    ("IsStoryQuest", is_story),
    ("GetQuestLogPortraitTurnIn", checked::<()>),
    ("GetRewardNumSkillUps", push_zero),
    ("GetRewardSkillLineID", push_zero),
    ("ClearAutoAcceptQuestSound", checked::<()>),
    // No quest reward has a treasure picker.
    ("GetNumTreasurePickerItems", push_zero),
    ("GetTreasurePickerItemInfo", treasure_picker_item),
    ("QuestLogRewardHasTreasurePicker", push_false::<()>),
    // No map has a dig site or a task area.
    ("ArchaeologyGetIconInfo", dig_site_icon),
    ("ArchaeologyMapUpdateAll", update_dig_sites),
    ("ArcheologyGetVisibleBlobID", dig_site_blob),
    ("GetTaskPOIs", task_areas),
    ("SetPOIIconOverlapDistance", set_overlap_distance),
    ("SetPOIIconOverlapPushDistance", set_overlap_push_distance),
];

fn push_number(state: &mut LuaState, number: f64) -> LuaResult<u32> {
    state.push(Val::Num(number));
    Ok(1)
}

fn push_flag(state: &mut LuaState, flag: bool) -> LuaResult<u32> {
    state.push(Val::Bool(flag));
    Ok(1)
}

fn push_zero(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 0.0)
}

/// A value of the row at the index in argument 1; none without a row.
fn dialog_row<T>(
    state: &LuaState,
    usage: &str,
    rows: fn(&GossipState) -> &[GossipQuestRow],
    value: fn(&GossipQuestRow) -> T,
) -> LuaResult<Option<T>> {
    let index = usize::try_from(usage_integer(state, usage)?).unwrap_or(0);
    let sim = borrow_state(state)?;
    let row = index
        .checked_sub(1)
        .and_then(|row| rows(&sim.gossip).get(row));
    Ok(row.map(value))
}

fn active_level(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetActiveLevel(index)";
    let level = dialog_row(
        state,
        usage,
        |gossip| &gossip.active_quests,
        |row| row.quest_level,
    )?;
    push_number(state, level.unwrap_or(0).into())
}

fn available_level(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetAvailableLevel(index)";
    let level = dialog_row(
        state,
        usage,
        |gossip| &gossip.available_quests,
        |row| row.quest_level,
    )?;
    push_number(state, level.unwrap_or(0).into())
}

fn available_is_trivial(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: IsAvailableQuestTrivial(index)";
    let trivial = dialog_row(
        state,
        usage,
        |gossip| &gossip.available_quests,
        |row| row.is_trivial,
    )?;
    push_flag(state, trivial.unwrap_or(false))
}

fn auto_launched(state: &mut LuaState) -> LuaResult<u32> {
    let launched = {
        let sim = borrow_state(state)?;
        open_quest_id(&sim).is_some_and(|id| sim.quest_log_entries.auto_launched.contains(&id))
    };
    push_flag(state, launched)
}

fn is_daily(state: &mut LuaState) -> LuaResult<u32> {
    let daily = open_quest_frequency(state)? == Some(DAILY);
    push_flag(state, daily)
}

fn is_weekly(state: &mut LuaState) -> LuaResult<u32> {
    let weekly = open_quest_frequency(state)? == Some(WEEKLY);
    push_flag(state, weekly)
}

/// The frequency in the row of the quest whose panel is open.
fn open_quest_frequency(state: &LuaState) -> LuaResult<Option<i32>> {
    let sim = borrow_state(state)?;
    let Some(quest_id) = open_quest_id(&sim) else {
        return Ok(None);
    };
    let gossip = &sim.gossip;
    let mut rows = gossip.available_quests.iter().chain(&gossip.active_quests);
    let row = rows.find(|row| i32::try_from(row.quest_id) == Ok(quest_id));
    Ok(row.and_then(|row| row.frequency))
}

fn count_tasks(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        let entries = sim.quest_log_entries.entries.iter();
        entries.filter(|entry| entry.info_flags.is_task).count()
    };
    push_number(state, count as f64)
}

fn quest_expansion(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: GetQuestExpansion(questID)")?;
    push_zero(state)
}

fn is_breadcrumb(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: IsBreadcrumbQuest(questID)")?;
    push_flag(state, false)
}

fn is_story(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: IsStoryQuest(questID)")?;
    push_flag(state, false)
}

/// VERIFIED: an index below 1 gives no value; an item that is absent gives nil, nil, 1, 0, nil, nil.
fn treasure_picker_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = usage_integer(state, "Usage: GetTreasurePickerItemInfo(index [, questID])")?;
    if index < 1 {
        return Ok(0);
    }
    let absent = [
        Val::Nil,
        Val::Nil,
        Val::Num(1.0),
        Val::Num(0.0),
        Val::Nil,
        Val::Nil,
    ];
    for value in absent {
        state.push(value);
    }
    Ok(absent.len() as u32)
}

fn dig_site_icon(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: ArchaeologyGetIconInfo(index)")?;
    Ok(0)
}

fn update_dig_sites(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: ArchaeologyMapUpdateAll(uiMapID)")?;
    push_zero(state)
}

fn dig_site_blob(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: ArcheologyGetVisibleBlobID(index)")?;
    push_zero(state)
}

fn task_areas(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Nil | Val::Table(_)) {
        return Err(plain_usage_error(state, "Usage: GetTaskPOIs([table])"));
    }
    let table = argument_table(state, 1)?;
    state.push(table);
    Ok(1)
}

/// The simulator does not move the icons of a map apart, so nothing reads the distance.
fn set_overlap_distance(state: &mut LuaState) -> LuaResult<u32> {
    usage_number(state, 1, "Usage: SetPOIIconOverlapDistance(distance)")?;
    Ok(0)
}

/// VERIFIED: the client checks the number and then does nothing with it.
fn set_overlap_push_distance(state: &mut LuaState) -> LuaResult<u32> {
    usage_number(state, 1, "Usage: SetPOIIconOverlapPushDistance(distance)")?;
    Ok(0)
}
