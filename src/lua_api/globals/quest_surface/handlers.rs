//! Quest surface handler functions registered into the Lua environment.

#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, create_table, table_set,
};
use crate::lua_bridge::FromStack;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::stack_val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

use super::data::{WORLD_QUESTS, WorldQuest, authored_title};
use crate::c_api::c_quest_log::{
    classify_quest_log_index, log_row_title, quest_at_log_index, quest_log_row,
};
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::sim_substates::{QuestLogEntry, QuestLogState};

pub fn find_world_quest(quest_id: i32) -> Option<&'static WorldQuest> {
    WORLD_QUESTS.iter().find(|q| q.quest_id == quest_id)
}

pub(crate) fn has_quest_data(state: &LuaState, quest_id: i32) -> LuaResult<bool> {
    if is_world_quest(quest_id) {
        return Ok(true);
    }
    let sim = borrow_state(state)?;
    let log = &sim.quest_log_entries;
    Ok(log.quest_descriptions.contains_key(&quest_id)
        || log
            .entries
            .iter()
            .chain(log.map_tasks.iter().flatten())
            .any(|row| row.quest_id == quest_id))
}

pub fn is_world_quest(quest_id: i32) -> bool {
    find_world_quest(quest_id).is_some()
}

fn quest_id_at(state: &LuaState, log_index: i32) -> LuaResult<Option<i32>> {
    let sim = borrow_state(state)?;
    let quest = quest_at_log_index(&sim.quest_log_entries, log_index);
    Ok(quest.map(|quest| quest.quest_id))
}

/// Ordinary quests are watched in log order; world quests have their own watch list.
#[cfg(not(classic_client_api))]
fn watched_quests(log: &QuestLogState) -> impl Iterator<Item = i32> {
    let quests = log.entries.iter().filter(|quest| !quest.is_world_quest);
    quests.map(|quest| quest.quest_id)
}

/// Mists, Era and Anniversary watch the quests that `AddQuestWatch` names.
#[cfg(classic_client_api)]
fn watched_quests(log: &QuestLogState) -> impl Iterator<Item = i32> {
    let listed = |id: &i32| log.entries.iter().any(|quest| quest.quest_id == *id);
    log.manual_watch_ids.iter().copied().filter(listed)
}

fn watched_quest_id_at_index(state: &LuaState, index: i32) -> LuaResult<Option<i32>> {
    let Some(position) = usize::try_from(index).ok().and_then(|i| i.checked_sub(1)) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(watched_quests(&sim.quest_log_entries).nth(position))
}

#[cfg(not(feature = "client-wowforever"))]
fn watch_index_for_quest_id(state: &LuaState, quest_id: i32) -> LuaResult<Option<i32>> {
    let sim = borrow_state(state)?;
    let position = watched_quests(&sim.quest_log_entries).position(|id| id == quest_id);
    Ok(position.map(|position| position as i32 + 1))
}

#[cfg(not(feature = "client-wowforever"))]
fn is_watched_row(state: &LuaState, log_index: i32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let quest = quest_at_log_index(&sim.quest_log_entries, log_index);
    let Some(quest) = quest else { return Ok(false) };
    Ok(watched_quests(&sim.quest_log_entries).any(|id| id == quest.quest_id))
}

fn log_index_for_quest(state: &LuaState, quest_id: i32) -> LuaResult<Option<i32>> {
    let row = quest_log_row(&borrow_state(state)?.quest_log_entries, quest_id);
    Ok(row.map(|row| row as i32))
}

pub(super) fn selected_quest_id(state: &LuaState) -> LuaResult<i32> {
    Ok(borrow_state(state)?
        .selected_quest_log_id
        .map(|id| id as i32)
        .unwrap_or(0))
}

pub(super) fn selected_log_index(state: &LuaState) -> LuaResult<i32> {
    let selected = selected_quest_id(state)?;
    Ok(log_index_for_quest(state, selected)?.unwrap_or(0))
}

pub(super) fn set_selected_quest_id(state: &mut LuaState, quest_id: i32) -> LuaResult<()> {
    let selected = (quest_id > 0).then_some(quest_id as u32);
    let mut sim = borrow_state_mut(state)?;
    #[cfg(not(feature = "client-wrath"))]
    if sim.selected_quest_log_id != selected {
        sim.quest_log_entries.readiness.dialog = None;
    }
    sim.selected_quest_log_id = selected;
    Ok(())
}

pub(super) fn selected_criteria_spell(
    state: &LuaState,
) -> LuaResult<Option<(i32, String, String, bool)>> {
    let sim_state = borrow_state(state)?;
    let Some(quest_id) = sim_state.selected_quest_log_id.map(|id| id as i32) else {
        return Ok(None);
    };
    let Some(entry) = sim_state
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
    else {
        return Ok(None);
    };
    let Some(spell_id) = entry.criteria_spell_id else {
        return Ok(None);
    };
    let spell_name = entry.criteria_spell_name.clone().unwrap_or_default();
    let spell_texture = entry.criteria_spell_texture.clone().unwrap_or_default();
    Ok(Some((
        spell_id,
        spell_name,
        spell_texture,
        entry.criteria_spell_finished,
    )))
}

pub(super) fn quest_list_index(state: &mut LuaState) -> LuaResult<usize> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as isize;
    Ok(index.saturating_sub(1) as usize)
}

pub(super) fn reward_items_for_quest(
    state: &LuaState,
    quest_id: i32,
) -> LuaResult<Vec<crate::lua_api::state::QuestRewardItem>> {
    let rewards = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .map(|entry| entry.reward_items.clone())
        .unwrap_or_default();
    Ok(rewards)
}

fn quest_has_rewards(state: &LuaState, quest_id: i32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let log = &sim.quest_log_entries;
    let entry = log.entries.iter().find(|entry| entry.quest_id == quest_id);
    if cfg!(feature = "retail-12-1-5")
        && log
            .currency_reward_choices
            .keys()
            .any(|(id, _)| *id == quest_id)
    {
        return Ok(true);
    }
    Ok(entry.is_some_and(|entry| {
        let fixed = !entry.reward_items.is_empty() || !entry.currency_rewards.is_empty();
        let choices = cfg!(feature = "retail-12-1-5") && !entry.reward_choices.is_empty();
        fixed || choices
    }))
}

pub(super) fn push_optional_i32(state: &mut LuaState, value: Option<i32>) {
    match value {
        Some(value) => state.push(Val::Num(value as f64)),
        None => state.push(Val::Nil),
    }
}

pub(super) fn push_optional_bool(state: &mut LuaState, value: Option<bool>) {
    match value {
        Some(value) => state.push(Val::Bool(value)),
        None => state.push(Val::Nil),
    }
}

pub(super) fn set_array_value(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    index: i32,
    value: Val,
) {
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Num(index as f64), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

/// The rows are those that `GetNumQuestLogEntries` counts. VERIFIED on Mists (answer 551), INFERRED
/// on Era and Anniversary: an index without a row also gives 17 values, with the quest ID 0.
pub fn get_quest_log_title(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetQuestLogTitle(index)";
    let index = read_usage_number(state, 1, NumberKind::Int32, usage)? as i32;
    let (row, shows_quest_id) = {
        let sim = borrow_state(state)?;
        (
            legacy_log_row(&sim.quest_log_entries, index),
            sim.cvars.get_bool("displayQuestID"),
        )
    };
    push_legacy_quest_log_title(state, row.unwrap_or_default(), shows_quest_id)
}

fn legacy_log_row(log: &QuestLogState, index: i32) -> Option<LegacyQuestLogTitle> {
    let title = log_row_title(log, index)?;
    let Some(quest) = quest_at_log_index(log, index) else {
        let zone_header = index == log.campaign_headers.visible_count() as i32 + 1;
        return Some(LegacyQuestLogTitle {
            title: Some(title),
            is_header: true,
            is_collapsed: zone_header && log.quests_collapsed,
            // The stock map collapses a header that is not on the map
            // (`Wrath/QuestMapFrame.lua:366`). INFERRED: a header is there with its quests.
            is_on_map: zone_header && !log.entries.is_empty(),
            ..LegacyQuestLogTitle::default()
        });
    };
    Some(LegacyQuestLogTitle {
        title: Some(title),
        level: quest.level,
        quest_id: quest.quest_id,
        is_complete: entry_is_complete(quest),
        is_on_map: true,
        ..LegacyQuestLogTitle::default()
    })
}

#[derive(Default)]
struct LegacyQuestLogTitle {
    /// INFERRED: nil without a row; the stock frames test it (`Wrath/QuestInfo.lua:132`).
    title: Option<String>,
    level: i32,
    /// 0 on a header.
    quest_id: i32,
    is_header: bool,
    is_collapsed: bool,
    is_complete: bool,
    is_on_map: bool,
    has_local_poi: bool,
    is_task: bool,
    is_bounty: bool,
    is_story: bool,
}

fn push_legacy_quest_log_title(
    state: &mut LuaState,
    row: LegacyQuestLogTitle,
    shows_quest_id: bool,
) -> LuaResult<u32> {
    let title = row
        .title
        .map_or(Val::Nil, |title| create_string(state, &title));
    state.push(title);
    state.push(Val::Num(row.level as f64));
    state.push(Val::Nil);
    state.push(Val::Bool(row.is_header));
    state.push(Val::Bool(row.is_collapsed));
    push_legacy_completion_flag(state, row.is_complete);
    state.push(Val::Num(0.0));
    state.push(Val::Num(f64::from(row.quest_id)));
    state.push(Val::Bool(false));
    state.push(Val::Bool(shows_quest_id));
    state.push(Val::Bool(row.is_on_map));
    state.push(Val::Bool(row.has_local_poi));
    state.push(Val::Bool(row.is_task));
    state.push(Val::Bool(row.is_bounty));
    state.push(Val::Bool(row.is_story));
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    Ok(17)
}

fn push_legacy_completion_flag(state: &mut LuaState, is_complete: bool) {
    if is_complete {
        state.push(Val::Num(1.0));
    } else {
        state.push(Val::Nil);
    }
}

fn entry_is_complete(quest: &QuestLogEntry) -> bool {
    quest.is_complete || (!crate::c_api::quest_objectives::ENABLED && quest.is_flagged_completed)
}

fn is_completed_quest(state: &LuaState, quest_id: i32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let mut quests = sim.quest_log_entries.entries.iter();
    Ok(quests
        .find(|quest| quest.quest_id == quest_id)
        .is_some_and(entry_is_complete))
}

pub fn get_quest_id_for_log_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let quest_id = quest_id_at(state, index)?.unwrap_or(0);
    state.push(Val::Num(quest_id as f64));
    Ok(1)
}

pub fn get_log_index_for_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    match log_index_for_quest(state, quest_id)? {
        Some(index) => {
            state.push(Val::Num(index as f64));
            Ok(1)
        }
        None => Ok(0),
    }
}

/// 0 for a quest outside the log: the stock callers compare the result with 0
/// without a nil check (Classic/WorldFrame.lua:64, Wrath/QuestMapFrame.lua:164).
pub fn get_quest_log_index_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let index = log_index_for_quest(state, quest_id)?.unwrap_or(0);
    state.push(Val::Num(index as f64));
    Ok(1)
}

pub fn select_quest_log_entry(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let row = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        classify_quest_log_index(log, index)
            .map(|_| quest_at_log_index(log, index).map(|quest| quest.quest_id))
    };
    select_log_row(state, row)?;
    Ok(0)
}

/// Selects a log row: `Some(Some(id))` is a quest row, `Some(None)` a header row and
/// `None` no row. INFERRED: a header row keeps the selection, so that the stock header
/// click can collapse it; no row clears the selection.
pub(crate) fn select_log_row(state: &mut LuaState, row: Option<Option<i32>>) -> LuaResult<()> {
    match row {
        Some(None) => Ok(()),
        row => set_selected_quest_id(state, row.flatten().unwrap_or(0)),
    }
}

pub fn get_quest_log_selection(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(selected_log_index(state)? as f64));
    Ok(1)
}

pub fn get_quest_log_selected_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(selected_quest_id(state)? as f64));
    Ok(1)
}

/// Retail, PTR and Forever name the selected quest.
#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
pub fn get_abandon_quest_name(state: &mut LuaState) -> LuaResult<u32> {
    let selected = selected_quest_id(state)?;
    let Some(title) = quest_title_for_id(state, selected)? else {
        return Ok(0);
    };
    let title = create_string(state, &title);
    state.push(title);
    Ok(1)
}

/// Wrath and Classic name the quest that `SetAbandonQuest` marked.
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub fn get_abandon_quest_name(state: &mut LuaState) -> LuaResult<u32> {
    let title = {
        let sim = borrow_state(state)?;
        sim.abandon_quest_id.and_then(|id| {
            sim.quest_log_entries
                .entries
                .iter()
                .find(|row| row.quest_id as u32 == id)
                .map(|row| row.title.clone())
        })
    };
    let Some(title) = title else {
        return Ok(0);
    };
    let title = create_string(state, &title);
    state.push(title);
    Ok(1)
}

pub fn can_abandon_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let active = log_index_for_quest(state, quest_id)?.is_some();
    state.push(Val::Bool(active));
    Ok(1)
}

#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
pub fn get_abandon_quest_items(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

/// The stock popup shows the string in `"Abandon \"%s\", destroying %s?"`.
/// INFERRED: item names separated by commas; nil when the bags hold none.
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub fn get_abandon_quest_items(state: &mut LuaState) -> LuaResult<u32> {
    let names = crate::c_api::c_quest_log::actions::held_abandon_item_names(&*borrow_state(state)?);
    let value = match names.is_empty() {
        true => Val::Nil,
        false => create_string(state, &names.join(", ")),
    };
    state.push(value);
    Ok(1)
}

/// `GetQuestLogIsAutoComplete(questLogIndex)`: the quest completes without a quest giver.
/// INFERRED: false for a header and for an index without a row.
#[cfg(classic_client_api)]
pub fn get_quest_log_is_auto_complete(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let auto_complete = match quest_id_at(state, index)? {
        Some(quest_id) => borrow_state(state)?
            .quest_log_entries
            .readiness
            .auto_complete
            .contains(&quest_id),
        None => false,
    };
    state.push(Val::Bool(auto_complete));
    Ok(1)
}

/// One number, the quest info ID (clean room answer 377). An argument that is no number reads the
/// selected quest. A header, a bad index and a quest without a type give 0.
#[cfg(not(feature = "client-wrath"))]
pub fn get_quest_log_quest_type(state: &mut LuaState) -> LuaResult<u32> {
    let index = coerce_number(state, stack_val(state, 1));
    let quest_id = match index {
        Some(index) => quest_id_at(state, index as i32)?.unwrap_or(0),
        None => selected_quest_id(state)?,
    };
    let quest_type = quest_type_of(&borrow_state(state)?.quest_log_entries, quest_id);
    state.push(Val::Num(f64::from(quest_type.unwrap_or(0))));
    Ok(1)
}

/// The value of `C_QuestLog.GetQuestType`.
#[cfg(modern_retail_api)]
fn quest_type_of(log: &QuestLogState, quest_id: i32) -> Option<i32> {
    log.offer_classifications.get(&quest_id)?.quest_type
}

/// The first result of `GetQuestTagInfo`; these clients have no `C_QuestLog.GetQuestType`.
#[cfg(classic_client_api)]
pub(super) fn quest_type_of(log: &QuestLogState, quest_id: i32) -> Option<i32> {
    let quest = log.entries.iter().find(|quest| quest.quest_id == quest_id);
    quest?.tag_id
}

pub fn get_quest_log_pushable(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let pushable = crate::c_api::c_quest_log::share::selected_quest_is_pushable(state)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let pushable = false;
    state.push(Val::Bool(pushable));
    Ok(1)
}

pub fn get_quest_ui_map_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let map_id = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .and_then(|entry| entry.map_id)
        .unwrap_or(crate::c_api::c_map::DEFAULT_PLAYER_MAP_ID);
    state.push(Val::Num(map_id as f64));
    Ok(1)
}

pub(crate) fn quest_title_for_id(state: &LuaState, quest_id: i32) -> LuaResult<Option<String>> {
    let sim = borrow_state(state)?;
    if let Some(entry) = sim
        .quest_log_entries
        .entries
        .iter()
        .find(|row| row.quest_id == quest_id)
    {
        return Ok(Some(entry.title.clone()));
    }
    Ok(authored_title(quest_id).map(str::to_owned))
}

pub fn get_title_for_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let title = quest_title_for_id(state, quest_id)?.unwrap_or_else(|| "Quest".to_owned());
    let title_val = create_string(state, &title);
    state.push(title_val);
    Ok(1)
}

pub fn get_quest_link(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let Some(title) = quest_title_for_id(state, quest_id)? else {
        return Ok(0);
    };
    let link = create_string(
        state,
        &format!("|cffffff00|Hquest:{quest_id}|h[{title}]|h|r"),
    );
    state.push(link);
    Ok(1)
}

#[cfg(not(feature = "client-wowforever"))]
pub fn get_num_quest_watches(state: &mut LuaState) -> LuaResult<u32> {
    let count = watched_quests(&borrow_state(state)?.quest_log_entries).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(not(feature = "client-wowforever"))]
pub fn get_quest_id_for_quest_watch_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    match watched_quest_id_at_index(state, index)? {
        Some(quest_id) => {
            state.push(Val::Num(quest_id as f64));
            Ok(1)
        }
        None => Ok(0),
    }
}

#[cfg(not(feature = "client-wowforever"))]
pub fn get_quest_index_for_watch(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let log_index = match watched_quest_id_at_index(state, index)? {
        Some(quest_id) => log_index_for_quest(state, quest_id)?.unwrap_or(0),
        None => 0,
    };
    state.push(Val::Num(log_index as f64));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub fn quest_poi_get_quest_id_by_visible_index(state: &mut LuaState) -> LuaResult<u32> {
    let visible_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let (quest_id, log_index) = visible_quest_at_index(state, visible_index)?.unwrap_or((0, 0));
    state.push(Val::Num(quest_id as f64));
    state.push(Val::Num(log_index as f64));
    Ok(2)
}

#[cfg(not(feature = "client-wrath"))]
fn visible_quest_at_index(state: &LuaState, visible_index: i32) -> LuaResult<Option<(i32, i32)>> {
    if let Some(quest_id) = quest_id_at(state, visible_index)? {
        return Ok(Some((quest_id, visible_index)));
    }
    let Some(quest_id) = watched_quest_id_at_index(state, visible_index)? else {
        return Ok(None);
    };
    Ok(log_index_for_quest(state, quest_id)?.map(|log_index| (quest_id, log_index)))
}

#[cfg(not(feature = "client-wowforever"))]
pub fn get_quest_watch_index(state: &mut LuaState) -> LuaResult<u32> {
    let log_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let watch_index = match quest_id_at(state, log_index)? {
        Some(quest_id) => watch_index_for_quest_id(state, quest_id)?.unwrap_or(0),
        None => 0,
    };
    state.push(Val::Num(watch_index as f64));
    Ok(1)
}

#[cfg(not(feature = "client-wowforever"))]
pub fn get_quest_sort_index(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(classic_client_api)]
    return super::classic_quest_watch::get_quest_sort_index(state);
    #[cfg(not(classic_client_api))]
    get_quest_watch_index(state)
}

#[cfg(not(feature = "client-wowforever"))]
pub fn is_quest_watched(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let watched = is_watched_row(state, index)?;
    state.push(Val::Bool(watched));
    Ok(1)
}

pub fn is_quest_complete(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    state.push(Val::Bool(is_completed_quest(state, quest_id)?));
    Ok(1)
}

pub fn is_unit_on_quest(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let on_quest = quest_id_at(state, index)?.is_some();
    state.push(Val::Bool(on_quest));
    Ok(1)
}

pub fn noop(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn return_false(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

pub fn return_nil(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn should_show_quest_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    state.push(Val::Bool(quest_has_rewards(state, quest_id)?));
    Ok(1)
}

pub fn is_world_quest_fn(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    state.push(Val::Bool(is_world_quest(quest_id)));
    Ok(1)
}

pub fn is_quest_task(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    state.push(Val::Bool(is_world_quest(quest_id)));
    Ok(1)
}

pub fn is_on_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let active = log_index_for_quest(state, quest_id)?.is_some();
    state.push(Val::Bool(active));
    Ok(1)
}

pub fn get_quest_tag_info(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let info = create_table(state);
    if is_world_quest(quest_id) {
        table_set(state, info, "tagID", Val::Num(2.0));
        let tag_name = create_string_static(state, "World Quest");
        table_set(state, info, "tagName", tag_name);
        table_set(state, info, "worldQuestType", Val::Num(2.0));
        table_set(state, info, "quality", Val::Num(0.0));
        table_set(state, info, "isElite", Val::Bool(false));
        table_set(state, info, "displayExpiration", Val::Bool(true));
    } else {
        table_set(state, info, "tagID", Val::Num(0.0));
        let tag_name = create_string_static(state, "Quest");
        table_set(state, info, "tagName", tag_name);
        table_set(state, info, "quality", Val::Num(1.0));
        table_set(state, info, "isElite", Val::Bool(false));
        table_set(state, info, "displayExpiration", Val::Bool(false));
    }
    state.push(info);
    Ok(1)
}

/// `C_QuestLog.GetRequiredMoney([questID])`: the money that the turn-in asks for.
pub fn get_required_money(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = match Option::<i32>::from_stack(state, 1)? {
        Some(quest_id) => quest_id,
        None => selected_quest_id(state)?,
    };
    push_required_money(state, quest_id)
}

/// `GetQuestLogRequiredMoney([logRow])`: the same value for a quest log row.
pub fn get_quest_log_required_money(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = match Option::<i32>::from_stack(state, 1)? {
        Some(row) => {
            let sim = borrow_state(state)?;
            let quest = quest_at_log_index(&sim.quest_log_entries, row);
            quest.map_or(0, |quest| quest.quest_id)
        }
        None => selected_quest_id(state)?,
    };
    push_required_money(state, quest_id)
}

fn push_required_money(state: &mut LuaState, quest_id: i32) -> LuaResult<u32> {
    let money = {
        let sim = borrow_state(state)?;
        let requirements = sim.quest_log_entries.progress_requirements.get(&quest_id);
        requirements.map_or(0, |requirements| requirements.money)
    };
    state.push(Val::Num(f64::from(money)));
    Ok(1)
}

pub fn return_zero(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

pub fn get_quest_reward_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    crate::c_api::quest_reward_currencies::push_currency_rewards(state, quest_id)
}

pub fn get_quest_log_reward_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_index = i32::from_stack(state, 1)?;
    let quest_id = if has_reward_item_ids() {
        log_reward_quest(state, 2)?
    } else {
        i32::from_stack(state, 2)?
    };
    if item_index < 1 {
        return Ok(0);
    }
    let item = log_reward_item(state, quest_id, (item_index - 1) as usize)?;
    if !has_reward_item_ids() {
        return push_quest_reward_item(state, item);
    }
    // Forever Mainline/QuestInfo.lua:522–542 reads itemID as the sixth return.
    push_reward_row(state, item)
}

fn log_reward_item(
    state: &LuaState,
    quest_id: i32,
    index: usize,
) -> LuaResult<Option<crate::lua_api::state::QuestRewardItem>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .and_then(|entry| entry.reward_items.get(index).cloned()))
}

/// Whether the reward getters read the supplied rows. Wrath has its own getters.
fn has_reward_item_ids() -> bool {
    cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))
}

fn log_reward_quest(state: &LuaState, argument: i32) -> LuaResult<i32> {
    if let Some(quest_id) = Option::<i32>::from_stack(state, argument)? {
        return Ok(quest_id);
    }
    if has_reward_item_ids() {
        return Ok(borrow_state(state)?.selected_quest_log_id.unwrap_or(0) as i32);
    }
    Ok(0)
}

pub fn get_num_quest_log_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = log_reward_quest(state, 1)?;
    let count = if has_reward_item_ids() {
        reward_items_for_quest(state, quest_id)?.len()
    } else {
        0
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(crate) fn push_quest_reward_item(
    state: &mut LuaState,
    item: Option<crate::lua_api::state::QuestRewardItem>,
) -> LuaResult<u32> {
    let Some(item) = item else {
        return Ok(0);
    };
    let name_val = create_string(state, &item.name);
    let texture_val = create_string(state, &item.texture);
    state.push(name_val);
    state.push(texture_val);
    state.push(Val::Num(item.count as f64));
    state.push(Val::Num(item.quality as f64));
    state.push(Val::Bool(item.is_usable));
    Ok(5)
}

/// `push_quest_reward_item` and the item ID of the row, nil when the input names none.
pub(crate) fn push_reward_row(
    state: &mut LuaState,
    item: Option<crate::lua_api::state::QuestRewardItem>,
) -> LuaResult<u32> {
    let item_id = item.as_ref().and_then(|item| item.item_id);
    let count = push_quest_reward_item(state, item)?;
    if count == 0 {
        return Ok(0);
    }
    state.push(item_id_value(item_id));
    Ok(count + 1)
}

fn item_id_value(item_id: Option<u32>) -> Val {
    item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}

/// Pushes name, texture, count, quality and isUsable of the open progress row at a one-based
/// index, and returns the push count with the item ID of the row. The quality is that of the
/// item data. The row has no usability, thus isUsable is nil (INFERRED).
pub(crate) fn push_required_item(
    state: &mut LuaState,
    index: usize,
) -> LuaResult<(u32, Option<u32>)> {
    let (item, quality) = {
        let sim = borrow_state(state)?;
        let Some(item) = crate::c_api::quest_objectives::required_item(&sim, index) else {
            return Ok((0, None));
        };
        let info = item.item_id.and_then(|id| sim.item_info(id));
        (item.clone(), info.map(|info| info.quality))
    };
    let name = create_string(state, &item.name);
    let texture = create_string(state, &item.texture);
    state.push(name);
    state.push(texture);
    state.push(Val::Num(f64::from(item.required_amount)));
    state.push(quality.map_or(Val::Nil, |quality| Val::Num(f64::from(quality))));
    state.push(Val::Nil);
    Ok((5, item.item_id))
}

/// name, texture, count, quality, isUsable, itemID of a progress row.
pub(super) fn push_required_row(state: &mut LuaState, index: usize) -> LuaResult<u32> {
    let (count, item_id) = push_required_item(state, index)?;
    if count == 0 {
        return Ok(0);
    }
    state.push(item_id_value(item_id));
    Ok(count + 1)
}

pub fn get_suggested_group_size(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

pub fn get_next_waypoint_text(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn get_time_allowed(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

pub fn set_selected_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    set_selected_quest_id(state, quest_id)?;
    Ok(0)
}

pub fn get_selected_quest(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(selected_quest_id(state)? as f64));
    Ok(1)
}

pub fn request_load_quest_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let success = has_quest_data(state, quest_id)?;
    dispatch_event_now(
        state,
        "QUEST_DATA_LOAD_RESULT",
        &[Val::Num(quest_id as f64), Val::Bool(success)],
    )?;
    Ok(0)
}
