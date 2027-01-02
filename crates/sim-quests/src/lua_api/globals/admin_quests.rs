//! Rilua A_Admin handlers — quest NPC / gossip dialog seeding.

use crate::client_profile::{ACTIVE, ClientProfile, DEFAULT_MAX_PLAYER_LEVEL};
use crate::lua_api::globals::quest_surface::data::authored_title;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::table_get;
use crate::lua_api::sim_substates::{
    GossipQuestRow, GossipState, QuestRewardCurrency, QuestRewardItem,
};
use crate::lua_api::state::QuestLogEntry as RichQuestLogEntry;
#[cfg(feature = "client-wrath")]
use crate::lua_api::state::QuestRewardSpell;
use crate::lua_bridge::stack_val;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::Val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

const DEFAULT_QUEST_ID: u32 = 80000;
const DEFAULT_QUEST_TITLE: &str = "The Lost Expedition";
const COMPLETED_REWARD_QUEST_ID: u32 = 80001;
const INCOMPLETE_ACTIVE_QUEST_ID: u32 = 80000;
const AVAILABLE_MULTI_QUEST_ID: u32 = 80002;
/// Level of an invented quest. Forever follows the level cap; the other clients keep 80.
const ADMIN_QUEST_LEVEL: i32 = if matches!(ACTIVE, ClientProfile::WowForever) {
    DEFAULT_MAX_PLAYER_LEVEL
} else {
    80
};
const COMPLETED_REWARD_NAME: &str = "Earthen Lockbox";
const COMPLETED_REWARD_TEXTURE: &str = "Interface\\Icons\\INV_Box_01";
const QUEST_GREETING_TEXT: &str = "How can I help you, adventurer?";
const SET_QUEST_LOG_ENTRY_USAGE: &str =
    "Usage: A_Admin.SetQuestLogEntry(questID, title, isComplete)";
const SET_QUEST_LOG_REWARD_ITEMS_ERROR: &str =
    "SetQuestLogRewardItems: expected an existing quest and valid reward rows";

pub fn register_quests(b: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(all(feature = "retail-12-1-5", feature = "retail-12-0-5"))]
    let b = b.set_function(
        "RequestQuestAcceptConfirmation",
        request_quest_accept_confirmation,
    )?;
    let b = register_quest_state_inputs(b)?;
    let b = crate::c_api::c_quest_log::actions::register_admin(b)?;
    let b = register_quest_objective_inputs(b)?;
    let b = register_turn_in_responses(b)?;
    #[cfg(not(feature = "client-wrath"))]
    let b = b.set_function("SetQuestAutoLaunched", set_quest_auto_launched)?;
    b.set_function("OpenQuestNpc", open_quest_npc)?
        .set_function("OpenMultiQuestNpc", open_multi_quest_npc)?
        .set_function("CloseQuestNpc", close_quest_npc)
}

fn register_quest_objective_inputs(b: TableBuilder) -> LuaResult<TableBuilder> {
    let b = if crate::c_api::quest_objectives::ENABLED || cfg!(classic_client_api) {
        b.set_function(
            "SetQuestObjectives",
            super::admin_quest_objectives::set_quest_objectives,
        )?
    } else {
        b
    };
    let b = if crate::c_api::quest_objectives::ENABLED {
        b.set_function(
            "SetQuestReadiness",
            super::real::quest_dialog::set_quest_readiness,
        )?
    } else {
        b
    };
    let b = b.set_function(
        "SetQuestProgressRequirements",
        super::admin_quest_objectives::set_quest_progress_requirements,
    )?;
    let b = b.set_function(
        "SetQuestRequiredMoney",
        super::admin_quest_objectives::set_quest_required_money,
    )?;
    Ok(b)
}

fn register_quest_state_inputs(b: TableBuilder) -> LuaResult<TableBuilder> {
    let b = crate::c_api::quest_map_observations::register_admin(b)?;
    let b = crate::c_api::c_quest_info_system::register_favor_admin(b)?;
    let b = super::real::quest_reward_values::register_admin(b)?;
    let b = b.set_function("SetQuestRecordFlags", set_quest_record_flags)?;
    let b = b.set_function("SetQuestLogEntry", set_quest_log_entry)?;
    let b = b.set_function("SetQuestLogRewardItems", set_quest_log_reward_items)?;
    let b = b.set_function("SetQuestRewardChoices", set_quest_reward_choices)?;
    #[cfg(feature = "retail-12-1-5")]
    let b = b.set_function(
        "GetLastQuestSpecialItemUseRequest",
        last_special_item_use_request,
    )?;
    #[cfg(feature = "retail-12-1-5")]
    let b = b.set_function(
        "SetQuestGroupActivity",
        crate::c_api::c_lfg_list_search::set_quest_activity,
    )?;
    b.set_function("SetQuestGroupCreatable", set_quest_group_creatable)?
        .set_function("SetQuestLogSpecialItem", set_quest_log_special_item)
}

#[cfg(feature = "client-wrath")]
fn register_turn_in_responses(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function(
        "OfferQuestReward",
        super::real::wrath_quest_dialog::offer_response,
    )?
    .set_function(
        "TurnInSelectedQuest",
        super::real::wrath_quest_dialog::accept_response,
    )
}

#[cfg(not(feature = "client-wrath"))]
fn register_turn_in_responses(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("TurnInSelectedQuest", turn_in_selected_quest)
}

#[cfg(all(feature = "retail-12-1-5", feature = "retail-12-0-5"))]
fn request_quest_accept_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let quest_title = String::from_stack(state, 2)?;
    let pending_offer = crate::lua_api::methods::borrow_state(state)?
        .pending_quest_offer
        .as_ref()
        .map(|offer| offer.quest_id);
    let Some(quest_id) = pending_offer else {
        return Ok(0);
    };

    // Root both strings across allocations and every synchronous listener.
    let saved_top = state.top;
    let name = crate::lua_api::methods::create_string(state, &name);
    state.push(name);
    let quest_title = crate::lua_api::methods::create_string(state, &quest_title);
    state.push(quest_title);
    let result = dispatch_event_now(
        state,
        "QUEST_ACCEPT_CONFIRM",
        &[name, quest_title, rilua::Val::Num(quest_id as f64)],
    );
    state.top = saved_top;
    result?;
    Ok(0)
}

fn set_quest_log_entry(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    if quest_id <= 0 {
        return Err(runtime_error(SET_QUEST_LOG_ENTRY_USAGE));
    }
    let title = String::from_stack(state, 2)?;
    let is_complete = bool::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    set_supplied_quest_log_entry(&mut sim, quest_id, title, is_complete);
    Ok(0)
}

fn set_supplied_quest_log_entry(
    sim: &mut crate::lua_api::SimState,
    quest_id: i32,
    title: String,
    is_complete: bool,
) {
    if let Some(entry) = sim
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
    {
        entry.title = title;
        entry.is_complete = is_complete;
        return;
    }
    sim.quest_log_entries
        .entries
        .push(RichQuestLogEntry::new_supplied(
            quest_id,
            title,
            is_complete,
        ));
    sim.quest_log.push(quest_id as u32);
}

/// `SetQuestLogRewardItems(questID, items [, currencies [, spell]])`: the fixed rewards of a
/// quest. Without `currencies` the currency rows stay as they are. Only Wrath reads `spell`,
/// the reward spell; without it the spell stays as it is.
fn set_quest_log_reward_items(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let items = decode_quest_reward_items(state)?;
    let currencies = decode_quest_reward_currencies(state)?;
    #[cfg(feature = "client-wrath")]
    let spell = decode_quest_reward_spell(state)?;
    if quest_id <= 0 || !items.iter().all(valid_quest_reward_item) {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    let mut sim = borrow_state_mut(state)?;
    let entries = &mut sim.quest_log_entries.entries;
    let Some(entry) = entries.iter_mut().find(|entry| entry.quest_id == quest_id) else {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    };
    entry.reward_items = items;
    if let Some(currencies) = currencies {
        entry.currency_rewards = currencies;
    }
    #[cfg(feature = "client-wrath")]
    if let Some(spell) = spell {
        entry.reward_spell = Some(spell);
    }
    Ok(0)
}

/// Same rows as `SetQuestLogRewardItems`, stored as the choices `GetQuestReward` claims.
fn set_quest_reward_choices(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let items = decode_quest_reward_items(state)?;
    if quest_id <= 0 || !items.iter().all(valid_quest_reward_item) {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    let mut sim = borrow_state_mut(state)?;
    let entries = &mut sim.quest_log_entries.entries;
    let Some(entry) = entries.iter_mut().find(|entry| entry.quest_id == quest_id) else {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    };
    entry.reward_choices = items;
    Ok(0)
}

/// The flags of a quest record. Mask 8192 makes `QuestFlagsPVP` true for its offer, and on Wrath
/// mask 0x80000 makes `QuestGetAutoAccept` true.
fn set_quest_record_flags(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let flags = u32::from_stack(state, 2)?;
    if quest_id <= 0 {
        return Err(runtime_error(
            "SetQuestRecordFlags: expected a positive quest ID",
        ));
    }
    borrow_state_mut(state)?
        .quest_log_entries
        .abandon_record_flags
        .insert(quest_id, flags);
    Ok(0)
}

fn decode_quest_reward_items(state: &mut LuaState) -> LuaResult<Vec<QuestRewardItem>> {
    read_reward_rows(state, 2)?
        .into_iter()
        .map(|row| decode_quest_reward_item(state, row))
        .collect()
}

/// The optional third argument of `SetQuestLogRewardItems`.
fn decode_quest_reward_currencies(
    state: &mut LuaState,
) -> LuaResult<Option<Vec<QuestRewardCurrency>>> {
    if matches!(stack_val(state, 3), Val::Nil) {
        return Ok(None);
    }
    read_reward_rows(state, 3)?
        .into_iter()
        .map(|row| decode_quest_reward_currency(state, row))
        .collect::<LuaResult<Vec<_>>>()
        .map(Some)
}

/// The optional fourth argument of `SetQuestLogRewardItems`.
#[cfg(feature = "client-wrath")]
fn decode_quest_reward_spell(state: &mut LuaState) -> LuaResult<Option<QuestRewardSpell>> {
    let row = stack_val(state, 4);
    if matches!(row, Val::Nil) {
        return Ok(None);
    }
    if !matches!(row, Val::Table(_)) {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    let spell = QuestRewardSpell {
        spell_id: read_reward_field(state, row, "spellID")?,
        name: read_reward_field(state, row, "name")?,
        texture: read_reward_field(state, row, "texture")?,
        is_trade_skill: read_reward_field(state, row, "isTradeSkill")?,
        is_learned: read_reward_field(state, row, "isLearned")?,
    };
    if spell.spell_id == 0 || spell.name.is_empty() || spell.texture.is_empty() {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    Ok(Some(spell))
}

/// The rows of the table argument at `position`.
fn read_reward_rows(state: &LuaState, position: i32) -> LuaResult<Vec<Val>> {
    let Val::Table(rows_ref) = stack_val(state, position) else {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    };
    let rows = state
        .gc
        .tables
        .get(rows_ref)
        .ok_or_else(|| runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR))?;
    Ok((1..=rows.len(&state.gc.string_arena))
        .map(|index| rows.get_int(index as i64))
        .collect())
}

fn decode_quest_reward_item(state: &mut LuaState, row: Val) -> LuaResult<QuestRewardItem> {
    if !matches!(row, Val::Table(_)) {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    Ok(QuestRewardItem {
        name: read_reward_field(state, row, "name")?,
        texture: read_reward_field(state, row, "texture")?,
        count: read_reward_field(state, row, "count")?,
        quality: read_reward_field(state, row, "quality")?,
        is_usable: read_reward_field(state, row, "isUsable")?,
        item_id: read_reward_field(state, row, "itemID")?,
    })
}

/// A currency row needs a currency that the client knows.
fn decode_quest_reward_currency(state: &mut LuaState, row: Val) -> LuaResult<QuestRewardCurrency> {
    if !matches!(row, Val::Table(_)) {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    let currency = QuestRewardCurrency {
        currency_id: read_reward_field(state, row, "currencyID")?,
        name: read_reward_field(state, row, "name")?,
        texture: read_reward_field(state, row, "texture")?,
        total_reward_amount: read_reward_field(state, row, "amount")?,
        base_reward_amount: None,
    };
    let known = borrow_state_mut(state)?
        .currency_info
        .contains_key(&currency.currency_id);
    if !known || currency.total_reward_amount <= 0 {
        return Err(runtime_error(SET_QUEST_LOG_REWARD_ITEMS_ERROR));
    }
    Ok(currency)
}

fn read_reward_field<T: FromStack>(state: &mut LuaState, row: Val, key: &str) -> LuaResult<T> {
    let top = state.top;
    let field = table_get(state, row, key);
    state.push(field);
    let value = T::from_stack(state, -1);
    state.top = top;
    value
}

fn valid_quest_reward_item(item: &QuestRewardItem) -> bool {
    !item.name.is_empty()
        && !item.texture.is_empty()
        && item.count > 0
        && (0..=7).contains(&item.quality)
        && item.item_id.is_none_or(|item_id| item_id > 0)
}

fn set_quest_group_creatable(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let can_create = bool::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .quest_log_entries
        .group_creation_by_quest
        .insert(quest_id, can_create);
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn last_special_item_use_request(state: &mut LuaState) -> LuaResult<u32> {
    let request = crate::lua_api::methods::borrow_state(state)?
        .quest_log_entries
        .quest_special_item_inputs
        .use_requests
        .last()
        .copied();
    let Some(request) = request else { return Ok(0) };
    state.push(Val::Num(f64::from(request.quest_id)));
    state.push(Val::Num(f64::from(request.item_id)));
    Ok(2)
}

fn set_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let item_id = Option::<u32>::from_stack(state, 2)?;
    let items = &mut borrow_state_mut(state)?
        .quest_log_entries
        .quest_special_item_inputs
        .special_item_ids_by_log_index;
    if let Some(item_id) = item_id {
        items.insert(index, item_id);
    } else {
        items.remove(&index);
    }
    Ok(0)
}

/// `A_Admin.SetQuestAutoLaunched(questID, launched)`: `DeclineQuest` of that quest
/// closes the quest giver at once.
#[cfg(not(feature = "client-wrath"))]
fn set_quest_auto_launched(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let launched = bool::from_stack(state, 2)?;
    if quest_id <= 0 {
        return Err(runtime_error(
            "SetQuestAutoLaunched: expected positive quest ID",
        ));
    }
    let ids = &mut borrow_state_mut(state)?.quest_log_entries.auto_launched;
    if launched {
        ids.insert(quest_id);
    } else {
        ids.remove(&quest_id);
    }
    Ok(0)
}

pub(super) fn open_quest_npc(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<f64>::from_stack(state, 1)?
        .filter(|id| *id > 0.0)
        .map(|id| id as u32)
        .unwrap_or(DEFAULT_QUEST_ID);
    let title = Option::<String>::from_stack(state, 2)?
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| quest_title(quest_id));
    open_npc_gossip(state, read_greeting(state)?)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.gossip.active_quests.clear();
        sim.quest_log_entries.readiness.dialog = None;
        sim.gossip.available_quests = vec![GossipQuestRow {
            quest_id,
            quest_info_id: quest_id,
            quest_level: ADMIN_QUEST_LEVEL,
            title,
            is_complete: Some(false),
            ..Default::default()
        }];
        refresh_gossip_counts(&mut sim.gossip);
    }

    dispatch_event_now(state, "GOSSIP_SHOW", &[])?;
    Ok(0)
}

/// The optional third argument of the NPC openers.
fn read_greeting(state: &LuaState) -> LuaResult<String> {
    let greeting = Option::<String>::from_stack(state, 3)?;
    Ok(greeting.unwrap_or_else(|| QUEST_GREETING_TEXT.to_string()))
}

fn read_multi_quest_offer(state: &LuaState) -> LuaResult<GossipQuestRow> {
    let quest_id = Option::<u32>::from_stack(state, 1)?.unwrap_or(AVAILABLE_MULTI_QUEST_ID);
    let mut row = quest_row(quest_id, false);
    if let Some(title) = Option::<String>::from_stack(state, 2)?.filter(|title| !title.is_empty()) {
        row.title = title;
    }
    Ok(row)
}

pub(super) fn open_multi_quest_npc(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_multi_quest_offer(state)?;
    let greeting = read_greeting(state)?;
    open_npc_gossip(state, greeting)?;
    {
        let mut sim = borrow_state_mut(state)?;
        // The greeting has no offer or dialog, only the quest-giver interaction.
        #[cfg(not(feature = "client-wrath"))]
        sim.open_interaction(crate::c_api::c_player_interaction_manager::QUEST_GIVER_INTERACTION);
        sim.open_quest_npc();
        #[cfg(feature = "client-wowforever")]
        supply_multi_quest_npc_rows(&mut sim);
        sim.gossip.active_quests = vec![
            quest_row(COMPLETED_REWARD_QUEST_ID, true),
            quest_row(INCOMPLETE_ACTIVE_QUEST_ID, false),
        ];
        sim.gossip.available_quests = vec![available];
        seed_completed_quest_reward(&mut sim.quest_log_entries.entries);
        if crate::c_api::quest_objectives::ENABLED {
            for id in [COMPLETED_REWARD_QUEST_ID, INCOMPLETE_ACTIVE_QUEST_ID] {
                crate::c_api::quest_readiness::sync_gossip_readiness(&mut sim, id as i32);
            }
        }
        sim.quest_log_entries.readiness.dialog = None;
        refresh_gossip_counts(&mut sim.gossip);
    }

    dispatch_event_now(state, "QUEST_GREETING", &[])?;
    Ok(0)
}

pub(super) fn close_quest_npc(state: &mut LuaState) -> LuaResult<u32> {
    close_quest_giver(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.end_quest_giver();
        sim.quest_log_entries.readiness.dialog = None;
    }

    dispatch_event_now(state, "GOSSIP_CLOSED", &[])?;
    Ok(0)
}

/// Simulator-only selected-completed turn-in. No inventory/currency/XP grants.
/// Cached QuestLogDocumentation declares questID, xpReward, moneyReward;
/// zero rewards are authored policy, not inferred native reward amounts.
#[cfg(not(feature = "client-wrath"))]
fn turn_in_selected_quest(state: &mut LuaState) -> LuaResult<u32> {
    let turned_in = {
        let mut sim = borrow_state_mut(state)?;
        commit_selected_quest_turn_in(&mut sim)
    };
    if let Some(quest_id) = turned_in {
        dispatch_event_now(
            state,
            "QUEST_TURNED_IN",
            &[Val::Num(f64::from(quest_id)), Val::Num(0.0), Val::Num(0.0)],
        )?;
    }
    state.push(Val::Bool(turned_in.is_some()));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn commit_selected_quest_turn_in(sim: &mut crate::lua_api::SimState) -> Option<i32> {
    let selected = sim.selected_quest_log_id?;
    let quest_id = i32::try_from(selected).ok()?;
    if !sim.quest_log_entries.turn_in(quest_id) {
        return None;
    }
    sim.quest_log.retain(|id| *id != selected);
    sim.quest_watch_types.remove(&quest_id);
    clear_turned_in_quest_dialog(sim, quest_id);
    Some(quest_id)
}

pub(super) fn clear_turned_in_quest_dialog(sim: &mut crate::lua_api::SimState, quest_id: i32) {
    let matches_pending = sim
        .pending_quest_offer
        .as_ref()
        .is_some_and(|offer| offer.quest_id == quest_id);
    if matches_pending {
        sim.pending_quest_offer = None;
    }
    sim.selected_quest_log_id = None;
    sim.gossip
        .active_quests
        .retain(|row| row.quest_id != quest_id as u32);
    sim.gossip
        .available_quests
        .retain(|row| row.quest_id != quest_id as u32);
    refresh_gossip_counts(&mut sim.gossip);
}

#[cfg(feature = "client-wowforever")]
fn supply_multi_quest_npc_rows(sim: &mut crate::lua_api::SimState) {
    for (id, complete) in [(80000, false), (80001, true)] {
        if !sim
            .quest_log_entries
            .entries
            .iter()
            .any(|row| row.quest_id == id)
            && !sim.quest_log_entries.completed_quest_ids.contains(&id)
        {
            let mut row = RichQuestLogEntry::new_supplied(id, quest_title(id as u32), complete);
            row.map_id = Some(1436);
            sim.quest_log_entries.entries.push(row);
            sim.quest_log.push(id as u32);
        }
    }
    supply_multi_quest_npc_detail(sim);
}

#[cfg(feature = "client-wowforever")]
fn supply_multi_quest_npc_detail(sim: &mut crate::lua_api::SimState) {
    use crate::c_api::quest_objectives::{QuestObjective, QuestObjectiveProgress};
    sim.quest_log_entries
        .quest_descriptions
        .entry(80002)
        .or_insert_with(|| "The quartermaster needs supplies for the forward camp.".into());
    sim.quest_log_entries
        .objective_progress
        .entry(80002)
        .or_insert_with(|| QuestObjectiveProgress {
            objectives: vec![QuestObjective {
                text: "Deliver supplies to the quartermaster".into(),
                objective_type: "event".into(),
                finished: false,
                num_fulfilled: 0,
                num_required: 1,
                criteria_id: None,
                optional: false,
            }],
            ..Default::default()
        });
}

fn quest_row(quest_id: u32, is_complete: bool) -> GossipQuestRow {
    GossipQuestRow {
        quest_id,
        quest_info_id: quest_id,
        quest_level: ADMIN_QUEST_LEVEL,
        title: quest_title(quest_id),
        is_complete: Some(is_complete),
        ..Default::default()
    }
}

/// Closes an open quest giver before the player leaves it for another NPC, or none.
fn close_quest_giver(_state: &mut LuaState) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    super::real::quest_giver::close(_state)?;
    Ok(())
}

fn open_npc_gossip(state: &mut LuaState, greeting: String) -> LuaResult<()> {
    close_quest_giver(state)?;
    let mut sim = borrow_state_mut(state)?;
    sim.open_gossip_npc();
    let gossip = &mut sim.gossip;
    gossip.active = true;
    gossip.presentation = Default::default();
    gossip.option_actions.reset_dialog();
    gossip.text = greeting;
    gossip.options.clear();
    Ok(())
}

fn refresh_gossip_counts(gossip: &mut GossipState) {
    gossip.num_options = gossip.options.len() as i32;
    gossip.num_active_quests = gossip.active_quests.len() as i32;
    gossip.num_available_quests = gossip.available_quests.len() as i32;
}

fn seed_completed_quest_reward(entries: &mut [RichQuestLogEntry]) {
    let Some(entry) = entries
        .iter_mut()
        .find(|entry| entry.quest_id == COMPLETED_REWARD_QUEST_ID as i32)
    else {
        return;
    };
    if !entry.reward_items.is_empty() {
        return;
    }
    entry.reward_items.push(QuestRewardItem {
        name: COMPLETED_REWARD_NAME.to_string(),
        texture: COMPLETED_REWARD_TEXTURE.to_string(),
        count: 1,
        quality: 3,
        is_usable: true,
        item_id: None,
    });
}

fn quest_title(quest_id: u32) -> String {
    #[cfg(feature = "client-wowforever")]
    match quest_id {
        COMPLETED_REWARD_QUEST_ID => return "Defending the Gates".into(),
        INCOMPLETE_ACTIVE_QUEST_ID => return DEFAULT_QUEST_TITLE.into(),
        AVAILABLE_MULTI_QUEST_ID => return "Supply Run".into(),
        _ => {}
    }
    authored_title(quest_id as i32)
        .unwrap_or(DEFAULT_QUEST_TITLE)
        .to_string()
}
