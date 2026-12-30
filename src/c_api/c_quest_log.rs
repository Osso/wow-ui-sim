//! Quest queries projected from explicitly supplied simulator state.

#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
use super::helpers::read_untainted_signed32_argument;
#[cfg(feature = "client-wowforever")]
use super::helpers::set_table_array;
use super::helpers::{ensure_namespace, validate_supplied_relation_id};
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(feature = "client-wowforever")]
use crate::lua_api::methods::create_table_with_capacity;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_set, val_to_string,
};
use crate::lua_api::sim_substates::{QuestLogEntry, QuestLogState};
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
use std::time::Duration;

pub mod actions;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod callings;
pub(crate) mod campaign_headers;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod offer_classification;
pub mod portrait;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod share;

/// Map and categories highlighted by a quest. The default has no highlights.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuestAdditionalHighlights {
    pub ui_map_id: i32,
    pub world_quests: bool,
    pub world_quests_elite: bool,
    pub dungeons: bool,
    pub treasures: bool,
}

/// R88e.2 log-entry flags, separate from quest-record or category inputs.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuestInfoEntryFlags {
    pub is_task: bool,
    pub is_bounty: bool,
}

/// Quest slots of the player, `GetMaxNumQuests` (`docs/specs/quest-log-actions.md`).
pub(crate) const MAX_QUESTS: usize = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => 175,
    _ => 25,
};

/// The most quests that count against the limit, `GetMaxNumQuestsCanAccept`.
pub(crate) const MAX_QUESTS_CAN_ACCEPT: usize = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => 35,
    ClientProfile::WowForever => 40,
    ClientProfile::Era => 20,
    ClientProfile::Mists | ClientProfile::Anniversary | ClientProfile::Wrath => 25,
};

/// Zone header of the authored quests.
pub(crate) const QUEST_LOG_HEADER_TITLE: &str = match ACTIVE {
    ClientProfile::WowForever => "Westfall",
    ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::Mists => "Elwynn Forest",
    _ => "Khaz Algar",
};
#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
const SET_QUEST_TIMER_ERROR: &str =
    "A_Admin.SetQuestTimer: expected questID and nonnegative seconds or nil";

/// One timer supplied for the Forever and Wrath quest-timer consumers.
#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
#[derive(Debug, Clone)]
pub struct QuestTimer {
    pub quest_id: i32,
    pub initial_seconds: f64,
    pub supplied_at: Duration,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    share::register_admin(builder)
}

#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
pub(crate) fn register_timer_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetQuestTimer", set_quest_timer)
}

#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
fn set_quest_timer(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = read_untainted_signed32_argument(
        state,
        1,
        "A_Admin.SetQuestTimer",
        "questID must be a signed 32-bit number",
    )?;
    if quest_id <= 0 {
        return Err(runtime_error(SET_QUEST_TIMER_ERROR));
    }
    let timer = read_supplied_timer(state)?;
    let now = borrow_state(state)?.clock_elapsed();
    store_quest_timer(state, quest_id, timer, now)?;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "QUEST_LOG_UPDATE",
        &[],
    )?;
    Ok(0)
}

#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
fn store_quest_timer(
    state: &LuaState,
    quest_id: i32,
    seconds: Option<f64>,
    supplied_at: Duration,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let timers = &mut sim.quest_log_entries.timers;
    if let Some(seconds) = seconds {
        if let Some(existing) = timers.iter_mut().find(|timer| timer.quest_id == quest_id) {
            existing.initial_seconds = seconds;
            existing.supplied_at = supplied_at;
        } else {
            timers.push(QuestTimer {
                quest_id,
                initial_seconds: seconds,
                supplied_at,
            });
        }
    } else {
        timers.retain(|timer| timer.quest_id != quest_id);
    }
    Ok(())
}

#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
fn read_supplied_timer(state: &mut LuaState) -> LuaResult<Option<f64>> {
    let value = stack_val(state, 2);
    if matches!(value, Val::Nil) {
        return Ok(None);
    }
    read_timer_seconds(value).map(Some)
}

#[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
fn read_timer_seconds(value: Val) -> LuaResult<f64> {
    let Val::Num(seconds) = value else {
        return Err(runtime_error(SET_QUEST_TIMER_ERROR));
    };
    if !seconds.is_finite() || seconds < 0.0 || Duration::try_from_secs_f64(seconds).is_err() {
        return Err(runtime_error(SET_QUEST_TIMER_ERROR));
    }
    Ok(seconds)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn legacy_quest_log_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let time_left = {
        let sim = borrow_state(state)?;
        let selected = sim
            .selected_quest_log_id
            .and_then(|id| i32::try_from(id).ok());
        selected
            .filter(|quest_id| {
                sim.quest_log_entries
                    .entries
                    .iter()
                    .any(|entry| entry.quest_id == *quest_id)
            })
            .and_then(|quest_id| {
                sim.quest_log_entries
                    .timers
                    .iter()
                    .find(|timer| timer.quest_id == quest_id)
            })
            .map(|timer| {
                let deadline = timer.supplied_at.as_secs_f64() + timer.initial_seconds;
                (deadline - sim.clock_elapsed().as_secs_f64() - 1.0).max(0.0)
            })
    };
    state.push(time_left.map_or(Val::Nil, Val::Num));
    Ok(1)
}

pub(crate) fn register_info_queries(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_QuestLog")?;
    table_set_rust_fn_static(state, namespace, "GetInfo", get_info)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        // Retail QuestLogDocumentation.lua:643; Forever:652.
        table_set_rust_fn_static(state, namespace, "GetTitleForLogIndex", title_for_log_index)?;
        table_set_rust_fn_static(state, namespace, "IsQuestCalling", is_quest_calling)?;
        register_calling_availability(state)?;
        offer_classification::register(state, namespace)?;
    }
    #[cfg(feature = "client-wowforever")]
    table_set_rust_fn_static(state, namespace, "GetQuestTimers", get_quest_timers)?;
    if ACTIVE.uses_retail_model() {
        table_set_rust_fn_static(state, namespace, "IsQuestTask", is_quest_task)?;
        table_set_rust_fn_static(state, namespace, "IsQuestBounty", is_quest_bounty)?;
    }
    Ok(())
}

// VERIFIED (R88h212; Forever 70707): retain exact zero only for positive stored timers.
#[cfg(feature = "client-wowforever")]
fn quest_timer_remaining(timer: &QuestTimer, now: Duration) -> Option<(i32, f64)> {
    let elapsed = now.saturating_sub(timer.supplied_at).as_secs_f64();
    let remaining = timer.initial_seconds - elapsed;
    (timer.initial_seconds > 0.0 && remaining >= 0.0).then_some((timer.quest_id, remaining))
}

#[cfg(feature = "client-wowforever")]
fn get_quest_timers(state: &mut LuaState) -> LuaResult<u32> {
    let timers = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed();
        sim.quest_log_entries
            .timers
            .iter()
            .filter_map(|timer| quest_timer_remaining(timer, now))
            .collect::<Vec<_>>()
    };
    let result = create_table_with_capacity(state, timers.len());
    for (index, (quest_id, quest_timer)) in timers.into_iter().enumerate() {
        let info = create_table(state);
        table_set(state, info, "questID", Val::Num(f64::from(quest_id)));
        table_set(state, info, "questTimer", Val::Num(quest_timer));
        set_table_array(state, result, index as i64 + 1, info);
    }
    state.push(result);
    Ok(1)
}

// INFERRED from both pinned Mainline/MapUtil.lua:41; membership is supplied,
// not inferred from normal quest or world-quest classification.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_quest_calling(state: &mut LuaState) -> LuaResult<u32> {
    let id =
        validate_supplied_relation_id(stack_val(state, 1), "IsQuestCalling: expected questID")?;
    let present = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| sim.quest_log_entries.calling_quest_ids.contains(&id))
    };
    state.push(Val::Bool(present));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_calling_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "retail-12-1-5")]
    let builder = callings::register_admin(builder)?;
    offer_classification::register_admin(builder)?
        .set_function("SetQuestCalling", set_quest_calling)?
        .set_function("SetCallingsUnlocked", set_callings_unlocked)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_calling_availability(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever CovenantCallingsDocumentation.lua:11; R88h116.
    let namespace = ensure_namespace(state, "C_CovenantCallings")?;
    #[cfg(feature = "retail-12-1-5")]
    callings::register(state, namespace)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "AreCallingsUnlocked",
        are_callings_unlocked,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn are_callings_unlocked(state: &mut LuaState) -> LuaResult<u32> {
    let unlocked = borrow_state(state)?.quest_log_entries.callings_unlocked;
    state.push(Val::Bool(unlocked));
    Ok(1)
}

// INFERRED R88h116: independent supplied service observation, not native eligibility.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_callings_unlocked(state: &mut LuaState) -> LuaResult<u32> {
    let unlocked = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.quest_log_entries.callings_unlocked = unlocked;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_quest_calling(state: &mut LuaState) -> LuaResult<u32> {
    const ERROR: &str = "A_Admin.SetQuestCalling: expected positive integral questID and boolean";
    let id = validate_supplied_relation_id(stack_val(state, 1), ERROR)?
        .filter(|id| *id > 0)
        .ok_or_else(|| runtime_error(ERROR))?;
    let Val::Bool(calling) = stack_val(state, 2) else {
        return Err(runtime_error(ERROR));
    };
    let mut sim = borrow_state_mut(state)?;
    if calling {
        sim.quest_log_entries.calling_quest_ids.insert(id);
    } else {
        sim.quest_log_entries.calling_quest_ids.remove(&id);
    }
    Ok(0)
}

fn info_entry_flags(entry: &QuestLogEntry) -> QuestInfoEntryFlags {
    if ACTIVE.uses_retail_model() {
        entry.info_flags
    } else {
        QuestInfoEntryFlags {
            is_task: entry.is_world_quest,
            is_bounty: false,
        }
    }
}

fn is_quest_task(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let result = {
        let sim = borrow_state(state)?;
        let quests = &sim.quest_log_entries;
        if let Some(entry) = quests.entries.iter().find(|entry| entry.quest_id == id) {
            info_entry_flags(entry).is_task
        } else if quests.task_category_five.contains(&id) {
            quests.task_list_lookup_matches.contains(&id)
        } else if let Some(value) = quests.task_record_values.get(&id) {
            matches!(value, 3 | 5)
        } else {
            quests.task_list_lookup_matches.contains(&id)
        }
    };
    state.push(Val::Bool(result));
    Ok(1)
}

fn is_quest_bounty(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let result = borrow_state(state)?
        .quest_log_entries
        .bounty_category_matches
        .contains(&id);
    state.push(Val::Bool(result));
    Ok(1)
}

fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let log_index = i32::from_stack(state, 1)?;
    let kind = classify_quest_log_index(&borrow_state(state)?.quest_log_entries, log_index);
    let Some(kind) = kind else { return Ok(0) };
    let table = create_table(state);
    match kind {
        QuestLogIndexKind::Campaign(index) => {
            write_campaign_header(state, table, index, log_index)?
        }
        QuestLogIndexKind::Header => {
            write_header_identity_fields(state, table, log_index);
            write_header_constant_fields(state, table);
            let collapsed = borrow_state(state)?.quest_log_entries.quests_collapsed;
            table_set(state, table, "isCollapsed", Val::Bool(collapsed));
        }
        QuestLogIndexKind::Quest(index) => write_quest_row(state, table, index, log_index)?,
    }
    state.push(table);
    Ok(1)
}

fn write_campaign_header(
    state: &mut LuaState,
    table: Val,
    index: usize,
    log_index: i32,
) -> LuaResult<()> {
    let row = borrow_state(state)?
        .quest_log_entries
        .campaign_headers
        .visible[index]
        .clone();
    write_header_identity_fields(state, table, log_index);
    write_header_constant_fields(state, table);
    campaign_headers::write_log_fields(state, table, &row);
    Ok(())
}

fn write_quest_row(
    state: &mut LuaState,
    table: Val,
    index: usize,
    log_index: i32,
) -> LuaResult<()> {
    let (entry, campaign, auto_complete) = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        let entry = &log.entries[index];
        let campaign = log.campaign_ids.get(&entry.quest_id).copied().unwrap_or(0);
        (
            entry.clone(),
            campaign,
            quest_info_autocomplete(log, entry.quest_id),
        )
    };
    let flags = info_entry_flags(&entry);
    write_quest_identity_fields(state, table, &entry, log_index);
    write_quest_classification_flags(state, table, &entry);
    write_quest_constant_stub_fields(state, table, false);
    table_set(state, table, "isTask", Val::Bool(flags.is_task));
    table_set(state, table, "isBounty", Val::Bool(flags.is_bounty));
    table_set(state, table, "campaignID", Val::Num(f64::from(campaign)));
    table_set(state, table, "isAutoComplete", Val::Bool(auto_complete));
    Ok(())
}

fn quest_info_autocomplete(log: &QuestLogState, quest_id: i32) -> bool {
    let prior_flag =
        crate::c_api::quest_objectives::ENABLED && log.readiness.auto_complete.contains(&quest_id);
    if ACTIVE.uses_retail_model() {
        return log
            .info_record_autocomplete
            .get(&quest_id)
            .copied()
            .unwrap_or(prior_flag);
    }
    prior_flag
}

#[derive(Clone, Copy)]
pub(crate) enum QuestLogIndexKind {
    Campaign(usize),
    Header,
    Quest(usize),
}

pub(crate) fn classify_quest_log_index(
    log: &QuestLogState,
    log_index: i32,
) -> Option<QuestLogIndexKind> {
    let zero_based = usize::try_from(log_index.checked_sub(1)?).ok()?;
    let campaign_count = log.campaign_headers.visible.len();
    if zero_based < campaign_count {
        return Some(QuestLogIndexKind::Campaign(zero_based));
    }
    if log.entries.is_empty() {
        return None;
    }
    let regular_index = zero_based - campaign_count;
    if regular_index == 0 {
        return Some(QuestLogIndexKind::Header);
    }
    let quest_index = regular_index - 1;
    (quest_index < log.entries.len()).then_some(QuestLogIndexKind::Quest(quest_index))
}

/// The title of a 1-based log row, of a header or of a quest.
pub(crate) fn log_row_title(log: &QuestLogState, log_index: i32) -> Option<String> {
    Some(match classify_quest_log_index(log, log_index)? {
        QuestLogIndexKind::Campaign(index) => log.campaign_headers.visible[index].name.clone(),
        QuestLogIndexKind::Header => QUEST_LOG_HEADER_TITLE.to_owned(),
        QuestLogIndexKind::Quest(index) => log.entries[index].title.clone(),
    })
}

/// The quest of a 1-based log row; header rows and unused indices have none.
pub(crate) fn quest_at_log_index(log: &QuestLogState, log_index: i32) -> Option<&QuestLogEntry> {
    match classify_quest_log_index(log, log_index)? {
        QuestLogIndexKind::Quest(index) => log.entries.get(index),
        _ => None,
    }
}

/// 1-based log row of an active quest, after the header rows.
pub(crate) fn quest_log_row(log: &QuestLogState, quest_id: i32) -> Option<usize> {
    log.entries
        .iter()
        .position(|row| row.quest_id == quest_id)
        .map(|index| index + log.campaign_headers.visible_count() + 2)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn title_for_log_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = super::helpers::read_untainted_signed32_argument(
        state,
        1,
        "GetTitleForLogIndex",
        "Usage: C_QuestLog.GetTitleForLogIndex(questLogIndex)",
    )?;
    let title = log_row_title(&borrow_state(state)?.quest_log_entries, index);
    let value = title.map_or(Val::Nil, |title| create_string(state, &title));
    state.push(value);
    Ok(1)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn quest_log_title_projects_current_log_indices() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetQuestLogEntry(990001, 'First journey', false)
        A_Admin.SetQuestLogEntry(990002, 'Second journey', true)
        local a = C_QuestLog.GetLogIndexForQuestID(990001)
        local b = C_QuestLog.GetLogIndexForQuestID(990002)
        assert(a ~= b)
        assert(C_QuestLog.GetTitleForLogIndex(a) == 'First journey')
        assert(C_QuestLog.GetTitleForLogIndex(b) == 'Second journey')
        assert(C_QuestLog.GetTitleForLogIndex(1) == C_QuestLog.GetInfo(1).title)
        assert(C_QuestLog.GetTitleForLogIndex(100000) == nil)
    "#,
        )
        .unwrap();
}

fn write_header_identity_fields(state: &mut LuaState, t: Val, log_index: i32) {
    table_set(state, t, "questID", Val::Num(0.0));
    let title = create_string(state, QUEST_LOG_HEADER_TITLE);
    table_set(state, t, "title", title);
    table_set(state, t, "level", Val::Num(0.0));
    table_set(state, t, "questLogIndex", Val::Num(log_index as f64));
    table_set(state, t, "difficultyLevel", Val::Num(0.0));
    table_set(state, t, "isComplete", Val::Bool(false));
    table_set(state, t, "isFailed", Val::Bool(false));
}

fn write_quest_identity_fields(
    state: &mut LuaState,
    t: Val,
    entry: &QuestLogEntry,
    log_index: i32,
) {
    table_set(state, t, "questID", Val::Num(entry.quest_id as f64));
    let title = create_string(state, &entry.title);
    table_set(state, t, "title", title);
    table_set(state, t, "level", Val::Num(entry.level as f64));
    table_set(state, t, "questLogIndex", Val::Num(log_index as f64));
    table_set(state, t, "difficultyLevel", Val::Num(entry.level as f64));
    table_set(state, t, "isComplete", Val::Bool(entry.is_complete));
    table_set(state, t, "isFailed", Val::Bool(entry.is_failed));
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_zone_story_info(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = validate_supplied_relation_id(
        stack_val(state, 1),
        "GetZoneStoryInfo requires a uiMapID number",
    )?;
    let relation = match map_id {
        Some(map_id) => borrow_state(state)?.zone_story_info.get(&map_id).copied(),
        None => None,
    };
    if let Some((achievement_id, story_map_id)) = relation {
        state.push(Val::Num(f64::from(achievement_id)));
        state.push(Val::Num(f64::from(story_map_id)));
        Ok(2)
    } else {
        Ok(0)
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_zone_story_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetZoneStoryInfo", set_zone_story_info)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_zone_story_info(state: &mut LuaState) -> LuaResult<u32> {
    let ids = ["uiMapID", "achievementID", "storyMapID"];
    let mut parsed = [0; 3];
    for (index, name) in ids.iter().enumerate() {
        let id = validate_supplied_relation_id(
            stack_val(state, index as i32 + 1),
            "SetZoneStoryInfo requires positive integer IDs",
        )?;
        parsed[index] = id.filter(|id| *id > 0).ok_or_else(|| {
            runtime_error(format!(
                "SetZoneStoryInfo: {name} must be a positive integer"
            ))
        })?;
    }
    borrow_state_mut(state)?
        .zone_story_info
        .insert(parsed[0], (parsed[1], parsed[2]));
    Ok(0)
}

fn write_quest_classification_flags(state: &mut LuaState, t: Val, entry: &QuestLogEntry) {
    table_set(state, t, "isMeta", Val::Bool(entry.is_meta));
    table_set(state, t, "isWorldQuest", Val::Bool(entry.is_world_quest));
    table_set(state, t, "isOnMap", Val::Bool(entry.map_id.is_some()));
}

/// Fields that the sim always reports with a constant value — headers,
/// bounty/story categories, POI flags, sort/scaling toggles, and the
/// campaign/suggestedGroup identifiers we don't model.
fn write_quest_constant_stub_fields(state: &mut LuaState, t: Val, is_header: bool) {
    table_set(state, t, "isHeader", Val::Bool(is_header));
    table_set(state, t, "isCollapsed", Val::Bool(false));
    table_set(state, t, "isStory", Val::Bool(false));
    table_set(state, t, "hasLocalPOI", Val::Bool(false));
    table_set(state, t, "isHidden", Val::Bool(false));
    table_set(state, t, "overridesSortOrder", Val::Bool(false));
    table_set(state, t, "startEvent", Val::Bool(false));
    table_set(state, t, "isScaling", Val::Bool(false));
    table_set(state, t, "readyForTranslation", Val::Bool(false));
    table_set(state, t, "suggestedGroup", Val::Num(0.0));
}

fn write_header_constant_fields(state: &mut LuaState, t: Val) {
    table_set(state, t, "isBounty", Val::Bool(false));
    table_set(state, t, "isAutoComplete", Val::Bool(false));
    table_set(state, t, "isMeta", Val::Bool(false));
    table_set(state, t, "isWorldQuest", Val::Bool(false));
    table_set(state, t, "isTask", Val::Bool(false));
    table_set(state, t, "isOnMap", Val::Bool(false));
    write_quest_constant_stub_fields(state, t, true);
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    super::quest_map_observations::register(state)?;
    super::c_map_bounties::register_quest_queries(state)?;
    super::task_quest::register(state)?;
    actions::register(state)?;
    let namespace = ensure_namespace(state, "C_QuestLog")?;
    register_mainline_log_queries(state, namespace)?;
    #[cfg(modern_retail_api)]
    portrait::register(state, namespace)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    register_profile_log_queries(state, namespace)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetQuestAdditionalHighlights",
        additional_highlights,
    )?;
    #[cfg(feature = "client-wowforever")]
    register_forever_queries(state)?;
    #[cfg(feature = "retail-12-1-5")]
    share::register_legacy_command(state)?;
    if super::c_quest_log_watches::ENABLED {
        super::c_quest_log_watches::register(state)?;
    }
    Ok(())
}

type LogNamespace = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;

fn register_mainline_log_queries(state: &mut LuaState, namespace: LogNamespace) -> LuaResult<()> {
    // Retail and Forever QuestLogDocumentation.lua:46 declare this query.
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, namespace, "CanAbandonQuest", can_abandon_quest)?;
        // Retail QuestLogDocumentation.lua:675-689; Forever :693-707.
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        table_set_rust_fn_static(state, namespace, "GetZoneStoryInfo", get_zone_story_info)?;
    }
    // Retail/PTR/Forever QuestLogDocumentation.lua: difficulty :380-392,
    // IsUnitOnQuest :1033/:1066; UpdateCampaignHeaders :1269/:1302.
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        for (name, method) in [
            (
                "UpdateCampaignHeaders",
                campaign_headers::update_campaign_headers as rilua::RustFn,
            ),
            ("IsUnitOnQuest", is_unit_on_quest),
            ("GetQuestDifficultyLevel", get_quest_difficulty_level),
        ] {
            table_set_rust_fn_static(state, namespace, name, method)?;
        }
    }
    Ok(())
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn register_profile_log_queries(state: &mut LuaState, namespace: LogNamespace) -> LuaResult<()> {
    // Forever's parser is native-backed; Retail/PTR parser parity remains unknown.
    table_set_rust_fn_static(state, namespace, "IsAccountQuest", is_account_quest)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "QuestCanHaveWarModeBonus",
        quest_can_have_war_mode_bonus,
    )?;
    Ok(())
}

fn can_abandon_quest(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => crate::lua_api::methods::val_to_string(state, value)
            .and_then(|text| text.trim().parse::<f64>().ok()),
        _ => None,
    }
    .ok_or_else(|| {
        rilua::runtime_error("Usage: local canAbandon = C_QuestLog.CanAbandonQuest(questID)")
    })?;
    if !number.is_finite() || number < i32::MIN as f64 || number > i32::MAX as f64 {
        return Err(rilua::runtime_error("questID outside signed 32-bit range"));
    }
    let id = number as i32;
    let can_abandon = can_abandon_id(&*borrow_state(state)?, id)?;
    state.push(Val::Bool(can_abandon));
    Ok(1)
}

fn can_abandon_id(sim: &crate::lua_api::SimState, id: i32) -> LuaResult<bool> {
    let quests = &sim.quest_log_entries;
    let ready = id > 0
        && (quests.abandon_ready_ids.contains(&id)
            || quests.entries.iter().any(|entry| entry.quest_id == id));
    let classification = quests
        .abandon_classification_flags
        .get(&id)
        .copied()
        .unwrap_or(0);
    let flags = quests.abandon_record_flags.get(&id).copied().unwrap_or(0);
    let conditional_blocked = if ready && flags & 2048 != 0 {
        *quests.abandon_conditional_blocked.get(&id).ok_or_else(|| {
            rilua::runtime_error("quest abandon conditional state is not supplied")
        })?
    } else {
        false
    };
    Ok(ready && classification & 256 == 0 && !conditional_blocked)
}

#[cfg(feature = "client-wowforever")]
fn register_forever_queries(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_QuestLog")?;
    table_set_rust_fn_static(state, namespace, "IsEliteQuest", is_elite_quest)?;
    share::register_legacy_command(state)
}

#[cfg(feature = "client-wowforever")]
fn is_account_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = read_untainted_signed32_argument(
        state,
        1,
        "IsAccountQuest",
        "Usage: local isAccountQuest = C_QuestLog.IsAccountQuest(questID)",
    )?;
    let account = account_quest_for_id(state, Some(quest_id))?;
    state.push(Val::Bool(account));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn is_account_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = validate_supplied_relation_id(stack_val(state, 1), "questID must be a number")?;
    let account = account_quest_for_id(state, quest_id)?;
    state.push(Val::Bool(account));
    Ok(1)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn account_quest_for_id(state: &LuaState, quest_id: Option<i32>) -> LuaResult<bool> {
    let Some(quest_id) = quest_id.filter(|id| *id >= 1) else {
        return Ok(false);
    };
    let sim = borrow_state(state)?;
    Ok(sim
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .and_then(|entry| entry.is_account_quest)
        .unwrap_or(false))
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn quest_can_have_war_mode_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    #[cfg(feature = "retail-12-1-0")]
    let value = rilua::table_security::unwrap_secret(state, value)?;
    let quest_id = validate_supplied_relation_id(
        value,
        "C_QuestLog.QuestCanHaveWarModeBonus: questID must be a number",
    )?;
    let eligible = {
        let sim = borrow_state(state)?;
        quest_id.is_some_and(|id| sim.quest_war_mode_eligibility.contains(&id))
    };
    state.push(Val::Bool(eligible));
    Ok(1)
}

/// The player is on every active quest; a party member only on supplied ones.
pub(crate) fn unit_is_on_quest(
    sim: &crate::lua_api::state::SimState,
    unit: &str,
    quest_id: i32,
) -> bool {
    use crate::lua_api::globals::unit_misc::{
        existing_guid_for_unit, guid_for_unit, party_guid_for_index,
    };

    let log = &sim.quest_log_entries;
    let Some(guid) = existing_guid_for_unit(sim, unit).filter(|_| sim.party_group_active) else {
        return false;
    };
    if guid == guid_for_unit(sim, "player") {
        return log.entries.iter().any(|entry| entry.quest_id == quest_id);
    }
    let in_party = (0..sim.party_members.len()).any(|index| party_guid_for_index(index) == guid);
    in_party
        && log
            .party_quest_ids
            .get(&guid)
            .is_some_and(|quests| quests.contains(&quest_id))
}

fn is_unit_on_quest(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::val_to_string;

    let unit = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let unit = match unit {
        Val::Str(_) => val_to_string(state, unit).unwrap_or_default(),
        Val::Num(number) => number.to_string(),
        _ => return Err(rilua::runtime_error("IsUnitOnQuest requires a unit")),
    };
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let quest_id = validate_supplied_relation_id(value, "IsUnitOnQuest requires a questID")?;
    let on_quest = match quest_id.filter(|id| *id > 0) {
        Some(quest_id) => unit_is_on_quest(&*borrow_state(state)?, &unit, quest_id),
        None => false,
    };
    state.push(Val::Bool(on_quest));
    Ok(1)
}

/// UNKNOWN/EMULATED quest-difficulty-level: return the supplied rich row's level;
/// absent data is an error. Native tuning, unknown-ID, error and secrecy behavior
/// remain unverified. This is the existing model shared by declared profiles.
fn get_quest_difficulty_level(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = validate_supplied_relation_id(
        stack_val(state, 1),
        "C_QuestLog.GetQuestDifficultyLevel: questID must be a number",
    )?
    .ok_or_else(|| {
        rilua::runtime_error(
            "C_QuestLog.GetQuestDifficultyLevel: questID must be a finite i32 integer",
        )
    })?;
    let level = {
        let sim = borrow_state(state)?;
        sim.quest_log_entries
            .entries
            .iter()
            .find(|entry| entry.quest_id == quest_id)
            .map(|entry| entry.level)
    }
    .ok_or_else(|| {
        rilua::runtime_error(format!(
            "C_QuestLog.GetQuestDifficultyLevel: no supplied quest-log entry for questID {quest_id}"
        ))
    })?;
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn is_elite_quest(state: &mut LuaState) -> LuaResult<u32> {
    // Forever's QuestConstantsDocumentation declares this tag as QUEST_INFO_ELITE_ID.
    const ELITE_TAG_ID: i32 = 1;
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let quest_id =
        validate_supplied_relation_id(value, "C_QuestLog.IsEliteQuest: questID must be a number")?;
    let is_elite = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .any(|entry| Some(entry.quest_id) == quest_id && entry.tag_id == Some(ELITE_TAG_ID));
    state.push(Val::Bool(is_elite));
    Ok(1)
}

/// Project the quest's extra highlights, or the empty set if none are modeled.
/// The empty set uses the numeric map ID and four booleans declared by Blizzard.
fn additional_highlights(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.trim().parse().ok()),
        _ => None,
    };
    let quest_id = number
        .filter(|number: &f64| {
            number.is_finite() && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(number)
        })
        .ok_or_else(|| rilua::runtime_error("questID must be a finite i32 number"))?
        as i32;
    let row = borrow_state(state)?
        .quest_log_entries
        .additional_highlights
        .get(&quest_id)
        .copied()
        .unwrap_or_default();
    state.push(Val::Num(f64::from(row.ui_map_id)));
    state.push(Val::Bool(row.world_quests));
    state.push(Val::Bool(row.world_quests_elite));
    state.push(Val::Bool(row.dungeons));
    state.push(Val::Bool(row.treasures));
    Ok(5)
}

#[cfg(all(test, feature = "client-retail"))]
mod r88e2_tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn quest_task_no_row_uses_verified_lookup_priority() {
        let env = WowLuaEnv::new().unwrap();
        {
            let mut sim = env.state().borrow_mut();
            let quests = &mut sim.quest_log_entries;
            quests.task_category_five.extend([101_001, 101_002]);
            quests
                .task_list_lookup_matches
                .extend([101_001, 101_005, 101_006]);
            quests.task_record_values.extend([
                (101_002, 3),
                (101_003, 3),
                (101_004, 5),
                (101_005, 2),
            ]);
            let id = quests.entries[0].quest_id;
            quests.task_category_five.insert(id);
            quests.task_list_lookup_matches.insert(id);
            let mut duplicate = quests.entries[0].clone();
            duplicate.info_flags.is_task = true;
            quests.entries.push(duplicate);
        }
        env.exec(
            r#"
            assert(C_QuestLog.IsQuestTask(101001))
            assert(not C_QuestLog.IsQuestTask(101002))
            assert(C_QuestLog.IsQuestTask(101003))
            assert(C_QuestLog.IsQuestTask(101004))
            assert(not C_QuestLog.IsQuestTask(101005))
            assert(C_QuestLog.IsQuestTask(101006))
            assert(not C_QuestLog.IsQuestTask(101007))
            local row = C_QuestLog.GetInfo(2)
            assert(not row.isTask and not C_QuestLog.IsQuestTask(row.questID))
            local last = C_QuestLog.GetNumQuestLogEntries()
            assert(C_QuestLog.GetInfo(last).isTask)
        "#,
        )
        .unwrap();
    }
}
