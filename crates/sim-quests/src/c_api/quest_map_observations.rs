//! Host observations for the original World Map providers and task tooltip.

pub(crate) use sim_base::c_api::quest_map_observations::QuestMapSnapshot;
use sim_base::c_api::quest_map_observations::RacePoi;
pub mod invasion;
pub mod quest_line;

use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};

fn enabled() -> bool {
    ACTIVE.shares_retail_12_api()
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if enabled() {
        quest_line::register(state)?;
        invasion::register(state)?;
        for &(namespace, name, method) in METHODS {
            let table = ensure_namespace(state, namespace)?;
            table_set_rust_fn_static(state, table, name, method)?;
        }
    }
    Ok(())
}

const METHODS: &[(&str, &str, rilua::RustFn)] = &[
    ("C_AreaPoiInfo", "GetDragonridingRacesForMap", races_for_map),
    (
        "C_Minimap",
        "IsTrackingAccountCompletedQuests",
        tracks_account_completed,
    ),
    ("C_QuestLog", "GetActiveThreatMaps", active_threat_maps),
    (
        "C_QuestLog",
        "IsQuestCriteriaForBounty",
        is_bounty_criterion,
    ),
    ("C_TaskQuest", "GetQuestProgressBarInfo", task_percentage),
];

pub(crate) fn bounty_display(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::helpers::read_untainted_signed32_argument;
    let map = read_untainted_signed32_argument(state, 1, "GetBountySetInfoForMapID", "uiMapID")?;
    let display = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .bounty_displays
        .get(&map)
        .copied();
    let Some(display) = display else {
        state.push(Val::Nil);
        return Ok(1);
    };
    for number in [display.location, display.lock_quest_id, display.set_id] {
        state.push(Val::Num(f64::from(number)));
    }
    state.push(Val::Bool(display.is_activity_set));
    Ok(4)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if enabled() {
        return builder.set_function("SetQuestMapSnapshot", set_snapshot);
    }
    Ok(builder)
}

fn set_snapshot(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let snapshot: QuestMapSnapshot = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetQuestMapSnapshot: {error}")))?;
    if !snapshot
        .offers
        .iter()
        .all(quest_line::QuestLineOffer::valid)
        || !snapshot.races.values().flatten().all(RacePoi::valid)
        || !snapshot
            .invasion_details
            .values()
            .all(invasion::InvasionDetails::valid)
    {
        return Err(runtime_error(
            "SetQuestMapSnapshot: invalid offer, race POI or invasion",
        ));
    }
    borrow_state_mut(state)?.quest_log_entries.map_observations = snapshot;
    Ok(0)
}

fn ids_table(state: &mut LuaState, ids: impl IntoIterator<Item = i32>) -> Val {
    let table = create_table(state);
    for (index, id) in (1..).zip(ids) {
        set_table_array(state, table, index, Val::Num(f64::from(id)));
    }
    table
}

fn races_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let ids: Vec<_> = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .races
        .get(&map)
        .into_iter()
        .flatten()
        .map(|race| race.id)
        .collect();
    let table = ids_table(state, ids);
    state.push(table);
    Ok(1)
}

fn active_threat_maps(state: &mut LuaState) -> LuaResult<u32> {
    let maps = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .threat_maps
        .clone();
    if maps.is_empty() {
        return Ok(0);
    }
    let table = ids_table(state, maps);
    state.push(table);
    Ok(1)
}

fn is_bounty_criterion(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let bounty = i32::from_stack(state, 2)?;
    let matches = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .bounty_criteria
        .get(&bounty)
        .is_some_and(|quests| quests.contains(&quest));
    state.push(Val::Bool(matches));
    Ok(1)
}

fn task_percentage(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let percentage = borrow_state(state)?
        .quest_log_entries
        .objective_progress
        .get(&quest)
        .filter(|progress| {
            progress
                .objectives
                .iter()
                .any(|objective| objective.objective_type == "progressbar")
        })
        .and_then(|progress| progress.percentage);
    let Some(percentage) = percentage else {
        return Ok(0);
    };
    state.push(Val::Num(percentage));
    Ok(1)
}

fn tracks_account_completed(state: &mut LuaState) -> LuaResult<u32> {
    // MinimapConstantsDocumentation.lua: MinimapTrackingFilter.AccountCompletedQuests.
    const ACCOUNT_COMPLETED_TRACKING_BIT: u32 = 2_097_152;
    let tracking = borrow_state(state)?
        .cvars
        .get("minimapTrackedInfov4")
        .unwrap_or_default();
    let tracked = tracking.parse::<u32>().unwrap_or_default();
    state.push(Val::Bool(tracked & ACCOUNT_COMPLETED_TRACKING_BIT != 0));
    Ok(1)
}
