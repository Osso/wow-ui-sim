//! Supplied quest distance, task catalog queries and reward-cache readiness.

use super::helpers::{ensure_namespace, read_untainted_signed32_argument, set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::quest_surface::{data::WORLD_QUESTS, has_quest_data};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_api::sim_substates::QuestLogState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const METHODS: &[(&str, &str, RustFn)] = &[
    ("C_TaskQuest", "GetQuestZoneID", zone_id),
    ("C_TaskQuest", "GetThreatQuests", threat_quests),
    ("C_TaskQuest", "RequestPreloadRewardData", preload_reward),
    ("C_QuestLog", "GetDistanceSqToQuest", distance_squared),
    (
        "C_QuestLog",
        "GetQuestRewardCurrencyInfo",
        super::quest_reward_currencies::indexed_currency_reward,
    ),
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !super::c_quest_log_watches::ENABLED {
        return Ok(());
    }
    for &(namespace, name, method) in METHODS {
        let ns = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

pub(super) fn is_world_quest(log: &QuestLogState, id: i32) -> bool {
    let in_log = log
        .entries
        .iter()
        .any(|row| row.quest_id == id && row.is_world_quest);
    let in_catalog = match &log.map_tasks {
        Some(tasks) => tasks
            .iter()
            .any(|row| row.quest_id == id && row.is_world_quest),
        None => WORLD_QUESTS.iter().any(|row| row.quest_id == id),
    };
    in_log || in_catalog
}

fn zone_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_untainted_signed32_argument(state, 1, "GetQuestZoneID", "questID")?;
    let map = task_map(&borrow_state(state)?.quest_log_entries, id);
    let Some(map) = map else { return Ok(0) };
    state.push(Val::Num(f64::from(map)));
    Ok(1)
}

fn task_map(log: &QuestLogState, id: i32) -> Option<i32> {
    if let Some(tasks) = &log.map_tasks {
        return tasks.iter().find(|row| row.quest_id == id)?.map_id;
    }
    WORLD_QUESTS
        .iter()
        .find(|row| row.quest_id == id)
        .map(|row| row.map_id)
}

fn threat_quests(state: &mut LuaState) -> LuaResult<u32> {
    let quests = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .threat_quests
        .clone();
    let result = create_table(state);
    for (index, id) in quests.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(result);
    Ok(1)
}

fn distance_squared(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_untainted_signed32_argument(state, 1, "GetDistanceSqToQuest", "questID")?;
    let distance = borrow_state(state)?
        .quest_log_entries
        .quest_distances
        .get(&id)
        .copied();
    let Some((distance, on_continent)) = distance else {
        return Ok(0);
    };
    state.push(Val::Num(distance));
    state.push(Val::Bool(on_continent));
    Ok(2)
}

pub(crate) fn have_reward_data(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<f64>::from_stack(state, 1)?.unwrap_or_default() as i32;
    let pending = super::c_quest_log_watches::ENABLED
        && borrow_state(state)?
            .quest_log_entries
            .pending_task_rewards
            .contains(&id);
    let available = !pending && has_quest_data(state, id)?;
    state.push(Val::Bool(available));
    Ok(1)
}

fn preload_reward(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_untainted_signed32_argument(state, 1, "RequestPreloadRewardData", "questID")?;
    if !has_quest_data(state, id)? {
        return Ok(0);
    }
    let loaded = borrow_state_mut(state)?
        .quest_log_entries
        .pending_task_rewards
        .remove(&id);
    if loaded {
        dispatch_event_now(
            state,
            "QUEST_DATA_LOAD_RESULT",
            &[Val::Num(f64::from(id)), Val::Bool(true)],
        )?;
    }
    Ok(0)
}
