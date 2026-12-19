//! Host-supplied observations for the original `C_LootHistory` panel.

mod model;

use self::model::{DropObservation, Encounter, Reply};
use crate::c_api::{ensure_namespace, helpers::set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_fields,
};
pub use crate::lua_api::state_types::data::loot_history_model::LootHistoryState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register_c_loot_history(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }

    let namespace = ensure_namespace(state, "C_LootHistory")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAllEncounterInfos",
        get_all_encounter_infos,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetInfoForEncounter",
        get_info_for_encounter,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLootHistoryTime",
        get_loot_history_time,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSortedDropsForEncounter",
        get_sorted_drops_for_encounter,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSortedInfoForDrop",
        get_sorted_info_for_drop,
    )?;
    Ok(())
}

// INFERRED (R88h210): only an explicit host observation adds history, not a
// local choice or a frame closing. These events carry IDs, not a roll result.
pub(crate) fn publish_supplied_reply(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Retail {
        return Ok(());
    }
    let Some(json) = Option::<String>::from_stack(state, 2)? else {
        return Ok(());
    };
    let reply: Reply = serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("EndLootRoll history reply: {err}")))?;
    if !reply.is_valid() {
        return Err(runtime_error("EndLootRoll: invalid history reply"));
    }
    let encounter = Val::Num(f64::from(reply.encounter_id));
    let drop = Val::Num(f64::from(reply.drop.loot_list_id));
    borrow_state_mut(state)?.loot_history.put(reply);
    dispatch_event_now(state, "LOOT_HISTORY_UPDATE_ENCOUNTER", &[encounter])?;
    dispatch_event_now(state, "LOOT_HISTORY_UPDATE_DROP", &[encounter, drop])
}

fn get_all_encounter_infos(state: &mut LuaState) -> LuaResult<u32> {
    let encounters: Vec<_> = borrow_state(state)?
        .loot_history
        .sorted_encounters()
        .into_iter()
        .cloned()
        .collect();
    push_array(state, encounters, |state, row| encounter_table(state, &row))
}

fn get_info_for_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let encounter = borrow_state(state)?.loot_history.encounter(id).cloned();
    let row = encounter
        .as_ref()
        .map_or(Val::Nil, |row| encounter_table(state, row));
    state.push(row);
    Ok(1)
}

fn get_loot_history_time(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let time = if sim.loot_history.has_encounters() {
        sim.clock_elapsed().as_secs_f64()
    } else {
        0.0
    };
    drop(sim);
    state.push(Val::Num(time));
    Ok(1)
}

fn get_sorted_drops_for_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let drops = borrow_state(state)?
        .loot_history
        .encounter(id)
        .map(|row| row.sorted_drops().into_iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    push_array(state, drops, |state, row| drop_table(state, &row))
}

fn get_sorted_info_for_drop(state: &mut LuaState) -> LuaResult<u32> {
    let encounter = i32::from_stack(state, 1)?;
    let id = i32::from_stack(state, 2)?;
    let drop = borrow_state(state)?
        .loot_history
        .encounter(encounter)
        .and_then(|row| row.drops.get(&id))
        .cloned();
    let row = drop.as_ref().map_or(Val::Nil, |row| drop_table(state, row));
    state.push(row);
    Ok(1)
}

fn push_array<T>(
    state: &mut LuaState,
    rows: Vec<T>,
    project: impl Fn(&mut LuaState, T) -> Val,
) -> LuaResult<u32> {
    let array = create_table(state);
    state.push(array);
    for (index, row) in rows.into_iter().enumerate() {
        let value = project(state, row);
        set_table_array(state, array, index as i64 + 1, value);
    }
    Ok(1)
}

fn encounter_table(state: &mut LuaState, row: &Encounter) -> Val {
    let name = create_string(state, &row.name);
    create_table_with_fields(
        state,
        &[
            ("encounterID", Val::Num(f64::from(row.id))),
            ("encounterName", name),
            ("startTime", Val::Num(row.start_time)),
            ("duration", Val::Num(row.duration)),
        ],
    )
}

fn drop_table(state: &mut LuaState, row: &DropObservation) -> Val {
    let link = create_string(state, &row.item_hyperlink);
    let rolls = create_table(state);
    create_table_with_fields(
        state,
        &[
            ("lootListID", Val::Num(f64::from(row.id))),
            ("itemHyperlink", link),
            (
                "playerRollState",
                Val::Num(f64::from(row.player_roll_state)),
            ),
            ("isTied", Val::Bool(false)),
            ("allPassed", Val::Bool(false)),
            ("rollInfos", rolls),
            ("startTime", Val::Num(row.start_time)),
            ("duration", Val::Num(row.duration)),
        ],
    )
}
