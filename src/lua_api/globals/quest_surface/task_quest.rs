//! Quest map and C_TaskQuest handlers.

use crate::c_api::quest_objectives;
use crate::client_profile::ACTIVE;
#[cfg(feature = "client-wowforever")]
use crate::client_profile::ClientProfile;
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

use super::data::{SEEDED_WORLD_QUEST_TIME_LEFT_MINUTES, WORLD_QUESTS};
use super::handlers::set_array_value;

struct TaskMapRecord {
    quest_id: i32,
    map_id: i32,
    x: f64,
    y: f64,
    title: String,
    num_objectives: i32,
}

fn read_world_quests(state: &LuaState) -> LuaResult<Vec<TaskMapRecord>> {
    let sim = borrow_state(state)?;
    let log = &sim.quest_log_entries;
    if let Some(tasks) = &log.map_tasks {
        return Ok(tasks
            .iter()
            .filter_map(|quest| supplied_task_map_record(log, quest))
            .collect());
    }
    Ok(WORLD_QUESTS
        .iter()
        .map(|quest| TaskMapRecord {
            quest_id: quest.quest_id,
            map_id: quest.map_id,
            x: quest.x,
            y: quest.y,
            title: quest.title.into(),
            num_objectives: quest.num_objectives,
        })
        .collect())
}

fn supplied_task_map_record(
    log: &crate::lua_api::state::QuestLogState,
    quest: &crate::lua_api::state::QuestLogEntry,
) -> Option<TaskMapRecord> {
    let (x, y) = quest.waypoint?;
    Some(TaskMapRecord {
        quest_id: quest.quest_id,
        map_id: quest.map_id?,
        x,
        y,
        title: quest.title.clone(),
        num_objectives: quest_objectives::objective_count(log, quest.quest_id),
    })
}

/// Catalog availability minus this environment's recorded completions.
fn read_available_world_quests(state: &LuaState) -> LuaResult<Vec<TaskMapRecord>> {
    let quests = read_world_quests(state)?;
    let sim = borrow_state(state)?;
    Ok(quests
        .into_iter()
        .filter(|quest| {
            !sim.quest_log_entries
                .completed_quest_ids
                .contains(&quest.quest_id)
        })
        .collect())
}

pub fn quest_map_frame_get_focused_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let selected_quest_log_id = borrow_state(state)?.selected_quest_log_id;
    match selected_quest_log_id {
        Some(quest_id) => {
            state.push(Val::Num(quest_id as f64));
            Ok(1)
        }
        None => Ok(0),
    }
}

/// `QuestMapUpdateAllQuests()` — retail returns the number of POIs that
/// were found on the current world map. The sim mirrors the total quest-log
/// entry count so the seeded quest-map tests stay aligned with the same
/// surface that backs `C_QuestLog.GetNumQuestLogEntries()`.
#[cfg(not(feature = "client-wrath"))]
pub fn quest_map_update_all_quests(state: &mut LuaState) -> LuaResult<u32> {
    let entry_count = borrow_state(state)?.quest_log_entries.entries.len() as f64;
    state.push(Val::Num(entry_count));
    Ok(1)
}

/// Returns the selected quest's supplied timer on Forever, or one nil value
/// when this profile has no modeled timer state for the legacy query.
pub fn get_quest_log_time_left(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-wowforever")]
    if ACTIVE == ClientProfile::WowForever {
        return crate::c_api::c_quest_log::legacy_quest_log_time_left(state);
    }
    if ACTIVE.uses_retail_model() {
        state.push(Val::Nil);
        return Ok(1);
    }

    let selected = borrow_state(state)?.selected_quest_log_id;
    match selected {
        Some(quest_id)
            if read_available_world_quests(state)?
                .iter()
                .any(|quest| quest.quest_id == quest_id as i32) =>
        {
            state.push(Val::Num(SEEDED_WORLD_QUEST_TIME_LEFT_MINUTES as f64 * 60.0));
            Ok(1)
        }
        _ => Ok(0),
    }
}

#[cfg(any(modern_retail_api, classic_client_api))]
pub fn get_quest_log_special_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let item_id = borrow_state(state)?
        .quest_log_entries
        .quest_special_item_inputs
        .special_item_ids_by_log_index
        .get(&index)
        .copied();
    let Some(item_id) = item_id else {
        // INFERRED: R88g8 (native evidence pending); no item gives a nil start.
        return Ok(0);
    };
    let (start, duration) = {
        let sim = borrow_state(state)?;
        crate::c_api::item_spell::helpers::item_cooldown_pair(&sim, Some(item_id))
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

pub fn get_quest_log_special_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let sim = borrow_state(state)?;
    let inputs = &sim.quest_log_entries.quest_special_item_inputs;
    let Some(&item_id) = inputs.special_item_ids_by_log_index.get(&index) else {
        return Ok(0);
    };
    // INFERRED: an item without charges has 0 on the classic clients. The Mists tracker draws itself
    // again each frame while this value is nil (`Wrath/WatchFrame.lua:1305`).
    let no_charges = cfg!(classic_client_api).then_some(0);
    let charges = inputs
        .special_item_charges
        .get(&index)
        .copied()
        .or(no_charges);
    let (link, icon) = quest_item_presentation(&sim, item_id);
    drop(sim);
    let link = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(link);
    push_texture(state, icon);
    state.push(charges.map_or(Val::Nil, |count| Val::Num(f64::from(count))));
    state.push(Val::Bool(false));
    Ok(4)
}

// R88h262: the stock tracker consumes a link and file texture. The exact
// native owned-copy selection is UNKNOWN; use the first modeled carried copy.
fn quest_item_presentation(sim: &crate::lua_api::SimState, item_id: u32) -> (Option<String>, u32) {
    if !ACTIVE.uses_retail_model() && !cfg!(classic_client_api) {
        return (None, item_id);
    }
    let owned = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| {
            (0..=4).contains(bag) && item.item_id == item_id && item.stack_count > 0
        })
        .min_by_key(|(location, _)| *location);
    let Some((_, owned)) = owned else {
        return (None, item_id);
    };
    let Some(item) = sim.item_info(item_id) else {
        return (None, item_id);
    };
    let link = owned
        .hyperlink
        .clone()
        .or_else(|| crate::c_api::item_spell::item_link_for_id(sim, item_id));
    (link, item.icon_file_data_id)
}

// INFERRED from Blizzard_ObjectiveTrackerShared.lua:53–67.
#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
pub fn is_quest_log_special_item_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let inputs = &sim.quest_log_entries.quest_special_item_inputs;
    let range = inputs
        .special_item_ids_by_log_index
        .contains_key(&index)
        .then(|| inputs.special_item_in_range.get(&index).copied())
        .flatten();
    drop(sim);
    state.push(range.map_or(Val::Nil, |in_range| {
        Val::Num(if in_range { 1.0 } else { 0.0 })
    }));
    Ok(1)
}

/// A classic client uses the carried item, as a click in the bag does.
#[cfg(classic_client_api)]
pub fn use_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let item = borrow_state(state)?
        .quest_log_entries
        .quest_special_item_inputs
        .special_item_ids_by_log_index
        .get(&index)
        .copied();
    if let Some(item_id) = item {
        crate::c_api::item_spell::use_item_by_id(state, item_id, None)?;
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
pub fn use_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::c_quest_log::{QuestLogIndexKind, classify_quest_log_index};
    use crate::c_api::quest_special_item::QuestItemUseRequest;
    let index = i32::from_stack(state, 1)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let log = &mut sim.quest_log_entries;
    let Some(QuestLogIndexKind::Quest(entry)) = classify_quest_log_index(log, index) else {
        return Ok(0);
    };
    let inputs = &mut log.quest_special_item_inputs;
    if let Some(&item_id) = inputs.special_item_ids_by_log_index.get(&index) {
        let quest_id = log.entries[entry].quest_id;
        inputs
            .use_requests
            .push(QuestItemUseRequest { quest_id, item_id });
    }
    Ok(0)
}

pub fn get_reward_skill_points_nil_triplet(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(3)
}

/// INFERRED from R88cq: tracker callers consume area/map flags, objective count,
/// task name and objective-display classification from `GetTaskInfo`.
pub(crate) fn get_task_info(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let Some((task_map_id, num_objectives, title)) = task_info(state, quest_id)? else {
        return Ok(0);
    };
    let player_map_id = crate::c_api::c_map::best_map_for_player(state)?;
    let on_task_map = task_map_id.is_some_and(|map_id| f64::from(map_id) == player_map_id);
    state.push(Val::Bool(on_task_map));
    state.push(Val::Bool(on_task_map));
    state.push(Val::Num(f64::from(num_objectives)));
    let title = create_string(state, &title);
    state.push(title);
    // INFERRED from R88cq: no selected task is displayed as a tracker objective.
    state.push(Val::Bool(false));
    Ok(5)
}

fn task_info(state: &LuaState, quest_id: i32) -> LuaResult<Option<(Option<i32>, i32, String)>> {
    if let Some(quest) = read_available_world_quests(state)?
        .into_iter()
        .find(|quest| quest.quest_id == quest_id)
    {
        let count = if quest_objectives::ENABLED {
            quest_objectives::objective_count(
                &borrow_state(state)?.quest_log_entries,
                quest.quest_id,
            )
        } else {
            quest.num_objectives
        };
        return Ok(Some((Some(quest.map_id), count, quest.title.to_string())));
    }
    let sim = borrow_state(state)?;
    let Some(entry) = sim
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id && entry.info_flags.is_task)
    else {
        return Ok(None);
    };
    let count = quest_objectives::objective_count(&sim.quest_log_entries, quest_id);
    Ok(Some((entry.map_id, count, entry.title.clone())))
}

pub(crate) fn build_tasks_table(state: &mut LuaState) -> LuaResult<u32> {
    let result = match stack_val(state, 1) {
        Val::Nil => create_table(state),
        table @ Val::Table(_) => table,
        _ => return Err(rilua::runtime_error("Usage: GetTasksTable([table])")),
    };
    let Val::Table(reference) = result else {
        unreachable!()
    };
    let ids = collect_task_ids(state)?;
    let table = state.gc.tables.get_mut(reference).expect("live task table");
    let strings = &state.gc.string_arena;
    let mut cursor = Val::Nil;
    while let Some((key, _)) = table.next(cursor, strings)? {
        table.raw_set(key, Val::Nil, strings)?;
        cursor = key;
    }
    for (index, id) in (1..).zip(ids) {
        table.raw_set(Val::Num(f64::from(index)), Val::Num(f64::from(id)), strings)?;
    }
    state.push(result);
    Ok(1)
}

fn collect_task_ids(state: &LuaState) -> LuaResult<Vec<i32>> {
    let available = read_available_world_quests(state)?;
    let mut task_ids: HashSet<i32> = available.iter().map(|quest| quest.quest_id).collect();
    let task_entries: Vec<_> = {
        let sim = borrow_state(state)?;
        let completed = &sim.quest_log_entries.completed_quest_ids;
        sim.quest_log_entries
            .entries
            .iter()
            .filter(|entry| entry.info_flags.is_task && !completed.contains(&entry.quest_id))
            .map(|entry| entry.quest_id)
            .filter(|quest_id| task_ids.insert(*quest_id))
            .collect()
    };
    Ok(available
        .into_iter()
        .map(|quest| quest.quest_id)
        .chain(task_entries)
        .collect())
}

pub fn build_task_quest_info(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let result = create_table(state);
    let Val::Table(result_ref) = result else {
        unreachable!("create_table must return a table");
    };

    let available = read_available_world_quests(state)?;
    let matching_world_quests = available.into_iter().filter(|quest| quest.map_id == map_id);
    for (out_index, quest) in (1..).zip(matching_world_quests) {
        let info = create_table(state);
        table_set(state, info, "questID", Val::Num(quest.quest_id as f64));
        table_set(state, info, "x", Val::Num(quest.x));
        table_set(state, info, "y", Val::Num(quest.y));
        table_set(state, info, "mapID", Val::Num(quest.map_id as f64));
        let count = if quest_objectives::ENABLED {
            quest_objectives::objective_count(
                &borrow_state(state)?.quest_log_entries,
                quest.quest_id,
            )
        } else {
            quest.num_objectives
        };
        table_set(state, info, "numObjectives", Val::Num(f64::from(count)));
        table_set(state, info, "isMapIndicatorQuest", Val::Bool(false));
        set_array_value(state, result_ref, out_index, info);
    }

    state.push(result);
    Ok(1)
}

pub fn task_quest_is_active(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let active = read_available_world_quests(state)?
        .iter()
        .any(|quest| quest.quest_id == quest_id);
    state.push(Val::Bool(active));
    Ok(1)
}

pub fn does_map_show_task_quest_objectives(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let shows_objectives = read_available_world_quests(state)?
        .iter()
        .any(|quest| quest.map_id == map_id);
    state.push(Val::Bool(shows_objectives));
    Ok(1)
}

pub fn task_quest_get_quest_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let Some(quest) = read_world_quests(state)?
        .into_iter()
        .find(|row| row.quest_id == quest_id)
    else {
        return Ok(0);
    };
    let title = create_string(state, &quest.title);
    state.push(title);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    Ok(4)
}

pub fn task_quest_get_quest_location(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let (x, y) = read_world_quests(state)?
        .into_iter()
        .find(|row| row.quest_id == quest_id)
        .map(|q| (q.x, q.y))
        .unwrap_or((0.0, 0.0));
    state.push(Val::Num(x));
    state.push(Val::Num(y));
    Ok(2)
}

pub fn task_quest_time_left_minutes(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    if read_available_world_quests(state)?
        .iter()
        .any(|quest| quest.quest_id == quest_id)
    {
        state.push(Val::Num(SEEDED_WORLD_QUEST_TIME_LEFT_MINUTES as f64));
        return Ok(1);
    }
    Ok(0)
}

pub fn task_quest_time_left_seconds(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    if read_available_world_quests(state)?
        .iter()
        .any(|quest| quest.quest_id == quest_id)
    {
        state.push(Val::Num((SEEDED_WORLD_QUEST_TIME_LEFT_MINUTES * 60) as f64));
        return Ok(1);
    }
    Ok(0)
}

pub fn resolve_quest_ui_widget_set_by_type(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
    let widget_type = Option::<i32>::from_stack(state, 2)?.unwrap_or(0);
    let set_id = borrow_state(state)?
        .ui_widget_inputs
        .quest_sets
        .get(&(quest_id, widget_type))
        .copied();
    match set_id {
        Some(set_id) => {
            state.push(Val::Num(set_id));
            Ok(1)
        }
        None => Ok(0),
    }
}
