//! Two-stage quest abandonment and quest-log reward projections.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table, create_table_with_fields,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use std::collections::BTreeSet;

fn enabled() -> bool {
    ACTIVE.shares_retail_12_api()
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !enabled() && ACTIVE != ClientProfile::Ptr {
        return Ok(());
    }
    let ns = crate::c_api::ensure_namespace(state, "C_QuestLog")?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetQuestLogMajorFactionReputationRewards",
        major_rewards,
    )?;
    if !enabled() {
        return Ok(());
    }
    let methods: &[(&str, RustFn)] = &[
        ("SetAbandonQuest", mark_abandon),
        ("GetAbandonQuest", marked_quest),
        ("GetAbandonQuestItems", abandon_items),
        ("AbandonQuest", abandon),
        ("GetHeaderIndexForQuest", header_index),
        ("DoesQuestAwardReputationWithFaction", awards_reputation),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, ns, name, *method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    // The Wrath and Classic popups name the same supplied items.
    let legacy = cfg!(any(feature = "client-wrath", classic_client_api));
    if !enabled() && !legacy {
        return Ok(builder);
    }
    let builder = builder.set_function("SetQuestAbandonItems", set_abandon_items)?;
    if !enabled() {
        return Ok(builder);
    }
    builder.set_function("SetQuestMajorFactionRewards", set_major_rewards)
}

fn active_quest(sim: &SimState, id: i32) -> bool {
    sim.quest_log_entries
        .entries
        .iter()
        .any(|entry| entry.quest_id == id)
}

fn mark_abandon(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let id = sim
        .selected_quest_log_id
        .filter(|id| active_quest(&sim, *id as i32));
    sim.abandon_quest_id = match id {
        Some(id) if super::can_abandon_id(&sim, id as i32)? => Some(id),
        _ => None,
    };
    Ok(0)
}

fn marked_quest(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.abandon_quest_id;
    state.push(Val::Num(f64::from(id.unwrap_or_default())));
    Ok(1)
}

fn abandon_items(state: &mut LuaState) -> LuaResult<u32> {
    let rows = {
        let sim = borrow_state(state)?;
        sim.abandon_quest_id.and_then(|id| {
            sim.quest_log_entries
                .abandon_items
                .get(&(id as i32))
                .cloned()
        })
    };
    let Some(rows) = rows.filter(|rows| !rows.is_empty()) else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    for (index, id) in rows.into_iter().enumerate() {
        crate::c_api::helpers::set_table_array(
            state,
            table,
            index as i64 + 1,
            Val::Num(f64::from(id)),
        );
    }
    Ok(1)
}

fn abandon_selected(sim: &mut SimState) -> LuaResult<Option<(u32, BTreeSet<i32>)>> {
    let Some(id) = sim.abandon_quest_id else {
        return Ok(None);
    };
    if !super::can_abandon_id(sim, id as i32)? || !sim.quest_log_entries.abandon(id as i32) {
        return Ok(None);
    }
    sim.abandon_quest_id = None;
    sim.quest_log.retain(|quest| *quest != id);
    sim.quest_watch_types.remove(&(id as i32));
    if sim.selected_quest_log_id == Some(id) {
        sim.selected_quest_log_id = None;
    }
    if sim
        .pending_quest_offer
        .as_ref()
        .is_some_and(|offer| offer.quest_id as u32 == id)
    {
        sim.pending_quest_offer = None;
    }
    let bags = remove_quest_items(sim, id as i32);
    Ok(Some((id, bags)))
}

/// Names of the marked quest's items that are in the bags, in supplied order.
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) fn held_abandon_item_names(sim: &SimState) -> Vec<&'static str> {
    let marked = sim.abandon_quest_id;
    let items = marked.and_then(|id| sim.quest_log_entries.abandon_items.get(&(id as i32)));
    let held = |id: &u32| sim.bag_items.values().any(|item| item.item_id == *id);
    items
        .into_iter()
        .flatten()
        .filter(|id| held(id))
        .filter_map(|id| crate::items::get_item(*id))
        .map(|item| item.name)
        .collect()
}

/// Destroys the quest's supplied items and returns the changed bags.
pub(crate) fn remove_quest_items(sim: &mut SimState, id: i32) -> BTreeSet<i32> {
    let items = sim
        .quest_log_entries
        .abandon_items
        .remove(&id)
        .unwrap_or_default();
    let locations: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|(_, item)| items.contains(&item.item_id))
        .map(|(location, _)| *location)
        .collect();
    let mut bags = BTreeSet::new();
    for (bag, slot) in locations {
        sim.bag_items.remove(&(bag, slot));
        super::super::item_upgrade_eligibility::discard_location(
            sim,
            super::super::item_location::ItemSlot::Bag(bag, slot),
        );
        bags.insert(bag);
    }
    bags
}

fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    let removed = abandon_selected(&mut *borrow_state_mut(state)?)?;
    let Some((id, bags)) = removed else {
        return Ok(0);
    };
    if !bags.is_empty() {
        crate::c_api::new_items::publish_bag_receipts(state, bags)?;
    }
    // `wasReplayQuest` is false: the model has no replay quests.
    let payload = [Val::Num(f64::from(id)), Val::Bool(false)];
    dispatch_event_now(state, "QUEST_REMOVED", &payload)?;
    dispatch_event_now(state, "QUEST_LOG_UPDATE", &[])?;
    Ok(0)
}

fn set_abandon_items(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let items: Vec<u32> =
        serde_json::from_str(&json).map_err(|error| rilua::runtime_error(error.to_string()))?;
    let mut sim = borrow_state_mut(state)?;
    if !active_quest(&sim, id) || items.contains(&0) {
        return Err(rilua::runtime_error(
            "expected active quest and positive item IDs",
        ));
    }
    sim.quest_log_entries.abandon_items.insert(id, items);
    Ok(0)
}

fn header_index(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let found = active_quest(&*borrow_state(state)?, id);
    // The existing log projection has a single header at index 1.
    state.push(if found { Val::Num(1.0) } else { Val::Nil });
    Ok(1)
}

fn awards_reputation(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let faction = i32::from_stack(state, 2)?;
    let value = {
        let sim = borrow_state(state)?;
        let known = sim
            .quest_log_entries
            .entries
            .iter()
            .find(|row| row.quest_id == id);
        let check = |rows: &[(i32, i32)]| {
            rows.iter()
                .any(|(fid, amount)| *fid == faction && *amount > 0)
        };
        known.is_some_and(|row| check(&row.reward_factions))
            || sim
                .quest_log_entries
                .offer
                .major_faction_rewards
                .get(&id)
                .is_some_and(|rows| check(rows))
    };
    state.push(Val::Bool(value));
    Ok(1)
}

fn major_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let rows = {
        let sim = borrow_state(state)?;
        active_quest(&sim, id)
            .then(|| {
                sim.quest_log_entries
                    .offer
                    .major_faction_rewards
                    .get(&id)
                    .cloned()
            })
            .flatten()
    };
    let Some(rows) = rows else { return Ok(0) };
    let result = create_table(state);
    state.push(result);
    for (index, (faction, amount)) in rows.into_iter().enumerate() {
        let row = create_table_with_fields(
            state,
            &[
                ("factionID", Val::Num(f64::from(faction))),
                ("rewardAmount", Val::Num(f64::from(amount))),
            ],
        );
        crate::c_api::helpers::set_table_array(state, result, index as i64 + 1, row);
    }
    Ok(1)
}

fn set_major_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let rows: Vec<(i32, i32)> =
        serde_json::from_str(&json).map_err(|error| rilua::runtime_error(error.to_string()))?;
    let mut sim = borrow_state_mut(state)?;
    if !active_quest(&sim, id)
        || rows
            .iter()
            .any(|(faction, amount)| *faction <= 0 || *amount <= 0)
    {
        return Err(rilua::runtime_error(
            "expected active quest and positive faction/amount pairs",
        ));
    }
    sim.quest_log_entries
        .offer
        .major_faction_rewards
        .insert(id, rows);
    Ok(0)
}
