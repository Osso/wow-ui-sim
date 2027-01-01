//! Presentation of a quest that `A_Admin.SetQuestDetails` supplies.
//! See `docs/specs/quest-details.md`.

use crate::c_api::c_quest_log::quest_at_log_index;
use crate::lua_api::globals::real::admin_fields;
use crate::lua_api::globals::real::quest_reward_values::dialog_quest;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const SETTER: &str = "SetQuestDetails";

/// The record belongs to the quest ID, so it also covers an offer that is not in the log.
#[derive(Debug, Clone, Default)]
pub struct QuestDetails {
    /// Zero means that the quest suggests no group.
    pub suggested_group_size: u32,
    pub completion_text: Option<String>,
    pub waypoint_text: Option<String>,
    /// The objectives come one after the other.
    pub is_sequenced: bool,
    pub is_threat: bool,
    pub theme: Option<QuestTheme>,
}

/// `QuestTheme` of `QuestLogDocumentation.lua` without its optional map pin.
#[derive(Debug, Clone)]
pub struct QuestTheme {
    pub background: String,
    pub seal: String,
    pub signature: String,
    pub poi_icon: String,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function(SETTER, supply_details)
}

fn supply_details(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    if quest <= 0 {
        return Err(runtime_error("expected a positive quest ID"));
    }
    let record = stack_val(state, 2);
    if !matches!(record, Val::Table(_)) {
        return Err(runtime_error("SetQuestDetails expects a table"));
    }
    let details = QuestDetails {
        suggested_group_size: match table_get(state, record, "suggestedGroupSize") {
            Val::Nil => 0,
            _ => admin_fields::unsigned(state, record, SETTER, "suggestedGroupSize")?,
        },
        completion_text: admin_fields::optional_string(state, record, SETTER, "completionText")?,
        waypoint_text: admin_fields::optional_string(state, record, SETTER, "waypointText")?,
        is_sequenced: read_flag(state, record, "isSequenced")?,
        is_threat: read_flag(state, record, "isThreat")?,
        theme: read_theme(state, record)?,
    };
    let mut sim = borrow_state_mut(state)?;
    sim.quest_log_entries.details.insert(quest, details);
    Ok(0)
}

fn read_flag(state: &mut LuaState, record: Val, key: &str) -> LuaResult<bool> {
    match table_get(state, record, key) {
        Val::Nil => Ok(false),
        _ => admin_fields::boolean(state, record, SETTER, key),
    }
}

fn read_theme(state: &mut LuaState, record: Val) -> LuaResult<Option<QuestTheme>> {
    let theme = table_get(state, record, "theme");
    if matches!(theme, Val::Nil) {
        return Ok(None);
    }
    Ok(Some(QuestTheme {
        background: admin_fields::string(state, theme, SETTER, "background")?,
        seal: admin_fields::string(state, theme, SETTER, "seal")?,
        signature: admin_fields::string(state, theme, SETTER, "signature")?,
        poi_icon: admin_fields::string(state, theme, SETTER, "poiIcon")?,
    }))
}

pub(crate) fn details_of(sim: &SimState, quest: Option<i32>) -> QuestDetails {
    quest
        .and_then(|id| sim.quest_log_entries.details.get(&id).cloned())
        .unwrap_or_default()
}

/// The record of the quest ID in the first argument.
fn argument_details(state: &LuaState) -> LuaResult<QuestDetails> {
    let quest = Option::<i32>::from_stack(state, 1)?;
    Ok(details_of(&*borrow_state(state)?, quest))
}

fn push_optional_text(state: &mut LuaState, text: Option<String>) -> LuaResult<u32> {
    let Some(text) = text else {
        return Ok(0);
    };
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

pub(crate) fn suggested_group_size(state: &mut LuaState) -> LuaResult<u32> {
    let size = argument_details(state)?.suggested_group_size;
    state.push(Val::Num(f64::from(size)));
    Ok(1)
}

/// The global reads the quest of the NPC window.
pub(crate) fn dialog_suggested_group_size(state: &mut LuaState) -> LuaResult<u32> {
    let size = {
        let sim = borrow_state(state)?;
        details_of(&sim, dialog_quest(&sim)).suggested_group_size
    };
    state.push(Val::Num(f64::from(size)));
    Ok(1)
}

pub(crate) fn next_waypoint_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = argument_details(state)?.waypoint_text;
    push_optional_text(state, text)
}

/// `GetQuestLogCompletionText(questLogIndex)`.
pub(crate) fn completion_text(state: &mut LuaState) -> LuaResult<u32> {
    let row = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let text = {
        let sim = borrow_state(state)?;
        let quest = quest_at_log_index(&sim.quest_log_entries, row).map(|quest| quest.quest_id);
        details_of(&sim, quest).completion_text
    };
    push_optional_text(state, text)
}

pub(crate) fn is_sequenced(state: &mut LuaState) -> LuaResult<u32> {
    let flag = argument_details(state)?.is_sequenced;
    state.push(Val::Bool(flag));
    Ok(1)
}

pub(crate) fn is_threat(state: &mut LuaState) -> LuaResult<u32> {
    let flag = argument_details(state)?.is_threat;
    state.push(Val::Bool(flag));
    Ok(1)
}

pub(crate) fn theme(state: &mut LuaState) -> LuaResult<u32> {
    let Some(theme) = argument_details(state)?.theme else {
        return Ok(0);
    };
    let info = create_table(state);
    state.push(info);
    for (key, text) in [
        ("background", &theme.background),
        ("seal", &theme.seal),
        ("signature", &theme.signature),
        ("poiIcon", &theme.poi_icon),
    ] {
        let text = create_string(state, text);
        table_set(state, info, key, text);
    }
    Ok(1)
}

/// `C_QuestLog.GetTimeAllowed(questID)`: the limit and the elapsed time of a running quest timer.
pub(crate) fn time_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let times = {
        let sim = borrow_state(state)?;
        let timers = &sim.quest_log_entries.timers;
        let timer = timers.iter().find(|timer| timer.quest_id == quest);
        timer.map(|timer| {
            let elapsed = sim.clock_elapsed().saturating_sub(timer.supplied_at);
            (timer.initial_seconds, elapsed.as_secs_f64())
        })
    };
    let Some((total, elapsed)) = times.filter(|(total, elapsed)| elapsed < total) else {
        return Ok(0);
    };
    state.push(Val::Num(total));
    state.push(Val::Num(elapsed));
    Ok(2)
}
