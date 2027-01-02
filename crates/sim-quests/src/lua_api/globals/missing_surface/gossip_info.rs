//! `C_GossipInfo` probe surface backed by `SimState.gossip`.
//!
//! Migrates 4 entries off the namespace stub tables:
//!
//! - `C_GossipInfo.GetOptions()` — array of `GossipOptionUIInfo` tables
//! - `C_GossipInfo.GetActiveQuests()` — array of `GossipQuestUIInfo` tables
//! - `C_GossipInfo.GetAvailableQuests()` — array of `GossipQuestUIInfo` tables
//! - `C_GossipInfo.GetText()` — greeting/body text for the open gossip frame
//! - `C_GossipInfo.SelectAvailableQuest(questID)` — opens QUEST_DETAIL
//! - `C_GossipInfo.SelectActiveQuest(questID)` — opens QUEST_PROGRESS
//! - `C_GossipInfo.CloseGossip()` — closes the active gossip dialog

use super::{ensure_namespace, set_table_array};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_capacity,
    table_set,
};
use crate::lua_api::sim_substates::{GossipOption, GossipQuestRow};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::friendships::{Friendship, friendship};

const GOSSIP_FRIENDSHIP_HASH_FIELDS: usize = 11;
const GOSSIP_FRIENDSHIP_RANKS_HASH_FIELDS: usize = 2;
const GOSSIP_OPTION_HASH_FIELDS: usize = 11;
const GOSSIP_QUEST_HASH_FIELDS: usize = 12;

pub fn register_gossip_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_GossipInfo")?;
    crate::c_api::c_gossip_dialog::register(state)?;
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::c_gossip_info_poi::register(state)?;
    table_set_rust_fn_static(state, table_ref, "GetOptions", c_gossip_info_get_options)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActiveQuests",
        c_gossip_info_get_active_quests,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetAvailableQuests",
        c_gossip_info_get_available_quests,
    )?;
    table_set_rust_fn_static(state, table_ref, "GetText", c_gossip_info_get_text)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetFriendshipReputation",
        c_gossip_info_get_friendship_reputation,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetFriendshipReputationRanks",
        c_gossip_info_get_friendship_reputation_ranks,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SelectAvailableQuest",
        c_gossip_info_select_available_quest,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SelectActiveQuest",
        c_gossip_info_select_active_quest,
    )?;
    table_set_rust_fn_static(state, table_ref, "CloseGossip", c_gossip_info_close_gossip)?;
    Ok(())
}

fn c_gossip_info_get_options(state: &mut LuaState) -> LuaResult<u32> {
    let options = borrow_state(state)?.gossip.options.clone();
    let array = create_table(state);
    for (i, opt) in options.iter().enumerate() {
        let entry = push_option_table(state, opt);
        set_table_array(state, array, i as i64 + 1, entry);
    }
    state.push(array);
    Ok(1)
}

fn c_gossip_info_get_active_quests(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED: optional completion presence is independent of its payload.
    // Readiness mutation paths synchronize active rows before notifications.
    let rows = borrow_state(state)?.gossip.active_quests.clone();
    push_quest_array(state, &rows)
}

fn c_gossip_info_get_available_quests(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.gossip.available_quests.clone();
    push_quest_array(state, &rows)
}

fn c_gossip_info_get_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = borrow_state(state)?.gossip.text.clone();
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

fn c_gossip_info_select_available_quest(state: &mut LuaState) -> LuaResult<u32> {
    let Some(quest_id) = quest_id_arg(state)? else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let Some(row) = sim
            .gossip
            .available_quests
            .iter()
            .find(|row| row.quest_id == quest_id)
            .cloned()
        else {
            return Ok(0);
        };
        let offer = sim
            .quest_log_entries
            .snapshot_gossip_offer(&row)
            .map_err(|_| rilua::runtime_error("selected quest ID exceeds the rich-log range"))?;
        sim.quest_log_entries.readiness.dialog = None;
        sim.pending_quest_offer = Some(offer);
        sim.open_quest_npc();
        sim.selected_quest_log_id = Some(quest_id);
    }

    dispatch_event_now(state, "QUEST_DETAIL", &[])?;
    Ok(0)
}

fn c_gossip_info_select_active_quest(state: &mut LuaState) -> LuaResult<u32> {
    let Some(quest_id) = quest_id_arg(state)? else {
        return Ok(0);
    };
    crate::c_api::quest_readiness::select_active_dialog(state, quest_id)
}

fn c_gossip_info_close_gossip(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.gossip.active = false;
        sim.end_gossip_npc();
        sim.gossip.presentation = Default::default();
        sim.gossip.option_actions.reset_dialog();
        sim.quest_log_entries.readiness.dialog = None;
        sim.gossip.options.clear();
        sim.gossip.active_quests.clear();
        sim.gossip.available_quests.clear();
        sim.gossip.num_options = 0;
        sim.gossip.num_active_quests = 0;
        sim.gossip.num_available_quests = 0;
    }

    dispatch_event_now(state, "GOSSIP_CLOSED", &[])?;
    Ok(0)
}

fn quest_id_arg(state: &mut LuaState) -> LuaResult<Option<u32>> {
    Ok(Option::<f64>::from_stack(state, 1)?
        .filter(|id| *id > 0.0)
        .map(|id| id as u32))
}

/// GossipInfoDocumentation.lua, `FriendshipReputationInfo`. INFERRED from the stock consumers: a faction
/// without a friendship has the ID 0, and the last rank has no next threshold.
fn c_gossip_info_get_friendship_reputation(state: &mut LuaState) -> LuaResult<u32> {
    let faction = i32::from_stack(state, 1)?;
    let table = create_table_with_capacity(state, GOSSIP_FRIENDSHIP_HASH_FIELDS);
    match friendship(faction) {
        Some(friend) => set_friendship_fields(state, table, faction, friend)?,
        None => set_no_friendship_fields(state, table),
    }
    state.push(table);
    Ok(1)
}

fn set_no_friendship_fields(state: &mut LuaState, table: Val) {
    for field in [
        "friendshipFactionID",
        "standing",
        "maxRep",
        "texture",
        "reactionThreshold",
    ] {
        table_set(state, table, field, Val::Num(0.0));
    }
    for field in ["text", "reaction"] {
        let empty = create_string(state, "");
        table_set(state, table, field, empty);
    }
    table_set(state, table, "reversedColor", Val::Bool(false));
}

fn set_friendship_fields(
    state: &mut LuaState,
    table: Val,
    faction: i32,
    friend: &Friendship,
) -> LuaResult<()> {
    let standing = friendship_standing(state, faction)?;
    let index = friend.rank_index(standing);
    let rank = &friend.ranks[index];
    let numbers = [
        ("friendshipFactionID", faction),
        ("standing", standing),
        ("maxRep", friend.maximum),
        ("reactionThreshold", rank.threshold),
    ];
    for (field, value) in numbers {
        table_set(state, table, field, Val::Num(f64::from(value)));
    }
    table_set(state, table, "texture", Val::Num(f64::from(friend.texture)));
    let text = friend.text.replace("%s", rank.name);
    for (field, value) in [
        ("name", friend.name),
        ("text", &text),
        ("reaction", rank.name),
    ] {
        let value = create_string(state, value);
        table_set(state, table, field, value);
    }
    table_set(state, table, "reversedColor", Val::Bool(false));
    if let Some(next) = friend.ranks.get(index + 1) {
        table_set(
            state,
            table,
            "nextThreshold",
            Val::Num(f64::from(next.threshold)),
        );
    }
    if rank.color != 0 {
        table_set(
            state,
            table,
            "overrideColor",
            Val::Num(f64::from(rank.color)),
        );
    }
    Ok(())
}

fn friendship_standing(state: &LuaState, faction: i32) -> LuaResult<i32> {
    let sim = borrow_state(state)?;
    Ok(sim
        .reputation
        .faction(faction)
        .map_or(0, |row| row.standing))
}

fn c_gossip_info_get_friendship_reputation_ranks(state: &mut LuaState) -> LuaResult<u32> {
    let faction = i32::from_stack(state, 1)?;
    let standing = friendship_standing(state, faction)?;
    let (current, maximum) = friendship(faction).map_or((0, 0), |friend| {
        (friend.rank_index(standing) + 1, friend.ranks.len())
    });
    let table = create_table_with_capacity(state, GOSSIP_FRIENDSHIP_RANKS_HASH_FIELDS);
    table_set(state, table, "currentLevel", Val::Num(current as f64));
    table_set(state, table, "maxLevel", Val::Num(maximum as f64));
    state.push(table);
    Ok(1)
}

fn push_option_table(state: &mut LuaState, opt: &GossipOption) -> Val {
    let t = create_table_with_capacity(state, GOSSIP_OPTION_HASH_FIELDS);
    table_set(
        state,
        t,
        "gossipOptionID",
        Val::Num(opt.gossip_option_id as f64),
    );
    table_set(state, t, "orderIndex", Val::Num(opt.order_index as f64));
    let name = create_string(state, &opt.name);
    table_set(state, t, "name", name);
    table_set(state, t, "flags", Val::Num(opt.flags as f64));
    table_set(state, t, "icon", Val::Num(opt.icon as f64));
    match opt.spell_id {
        Some(id) => table_set(state, t, "spellID", Val::Num(id as f64)),
        None => table_set(state, t, "spellID", Val::Nil),
    }
    table_set(
        state,
        t,
        "selectOptionWhenOnlyOption",
        Val::Bool(opt.select_option_when_only_option),
    );
    push_option_availability(state, t, opt);
    t
}

/// GossipInfoDocumentation.lua:365 (Retail, Forever) and :295 (Mists, Era,
/// Anniversary), where the structure has no `rewards`.
fn push_option_availability(state: &mut LuaState, t: Val, opt: &GossipOption) {
    table_set(state, t, "status", Val::Num(f64::from(opt.status)));
    let icon = opt.override_icon_id;
    let icon = icon.map_or(Val::Nil, |id| Val::Num(f64::from(id)));
    table_set(state, t, "overrideIconID", icon);
    if let Some(text) = &opt.failure_description {
        let text = create_string(state, text);
        table_set(state, t, "failureDescription", text);
    }
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        let rewards = create_table(state);
        table_set(state, t, "rewards", rewards);
    }
}

fn push_quest_table(state: &mut LuaState, row: &GossipQuestRow) -> Val {
    let t = create_table_with_capacity(state, GOSSIP_QUEST_HASH_FIELDS);
    table_set(state, t, "questID", Val::Num(row.quest_id as f64));
    table_set(state, t, "questInfoID", Val::Num(row.quest_info_id as f64));
    table_set(state, t, "questLevel", Val::Num(row.quest_level as f64));
    let title = create_string(state, &row.title);
    table_set(state, t, "title", title);
    table_set(state, t, "isImportant", Val::Bool(row.is_important));
    table_set(state, t, "isLegendary", Val::Bool(row.is_legendary));
    table_set(state, t, "isMeta", Val::Bool(row.is_meta));
    table_set(state, t, "isTrivial", Val::Bool(row.is_trivial));
    table_set(state, t, "isIgnored", Val::Bool(row.is_ignored));
    match row.frequency {
        Some(f) => table_set(state, t, "frequency", Val::Num(f as f64)),
        None => table_set(state, t, "frequency", Val::Nil),
    }
    match row.is_complete {
        Some(b) => table_set(state, t, "isComplete", Val::Bool(b)),
        None => table_set(state, t, "isComplete", Val::Nil),
    }
    match row.repeatable {
        Some(b) => table_set(state, t, "repeatable", Val::Bool(b)),
        None => table_set(state, t, "repeatable", Val::Nil),
    }
    t
}

fn push_quest_array(state: &mut LuaState, rows: &[GossipQuestRow]) -> LuaResult<u32> {
    let array = create_table(state);
    for (i, row) in rows.iter().enumerate() {
        let entry = push_quest_table(state, row);
        set_table_array(state, array, i as i64 + 1, entry);
    }
    state.push(array);
    Ok(1)
}
