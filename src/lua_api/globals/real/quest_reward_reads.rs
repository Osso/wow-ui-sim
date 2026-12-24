//! Legacy quest reward reads (not Wrath, which has its own) and the Forever offer portrait.
//! Each reads the row that `GetQuestItemInfo` and the quest tooltips read.
//! `QuestUtils_GetBestQualityItemRewardIndex` selects an item from supplied rows;
//! `QuestInfo.lua` and `QuestFrameTemplates.xml` consume the item links.
//! INFERRED (R-ag10-18): empty indices or missing item identity return no values.

use crate::c_api::quest_readiness::{active_dialog_quest_id, dialog_row_quest_id};
use crate::lua_api::SimState;
use crate::lua_api::globals::quest_surface::push_reward_row;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::QuestLogEntry;
use crate::lua_bridge::FromStack;
#[cfg(modern_retail_api)]
use crate::lua_bridge::TableBuilder;
use rilua::Val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

fn selected_quest(state: &LuaState) -> LuaResult<Option<i32>> {
    Ok(borrow_state(state)?
        .selected_quest_log_id
        .and_then(|id| i32::try_from(id).ok()))
}

fn query_quest(state: &LuaState, arg: i32) -> LuaResult<Option<i32>> {
    Ok(Option::<i32>::from_stack(state, arg)?.or(selected_quest(state)?))
}

fn log_entry(sim: &SimState, quest: Option<i32>) -> Option<&QuestLogEntry> {
    sim.quest_log_entries
        .entries
        .iter()
        .find(|entry| Some(entry.quest_id) == quest)
}

/// The item ID of the `"reward"` or `"choice"` row at a one-based index.
pub(crate) fn quest_item_id(
    state: &LuaState,
    quest_id: i32,
    selector: &str,
    index: usize,
) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    let row = log_entry(&sim, Some(quest_id)).and_then(|entry| entry.reward_row(selector, index));
    Ok(row.and_then(|row| row.item_id).filter(|id| *id != 0))
}

fn item_choice_count(sim: &SimState, quest: Option<i32>) -> usize {
    log_entry(sim, quest).map_or(0, |entry| entry.reward_choices.len())
}

/// The highest supplied currency choice slot.
fn last_currency_choice(sim: &SimState, quest: Option<i32>) -> usize {
    sim.quest_log_entries
        .currency_reward_choices
        .keys()
        .filter(|(id, _)| Some(*id) == quest)
        .map(|(_, slot)| *slot as usize)
        .max()
        .unwrap_or_default()
}

fn get_num_quest_choices(state: &mut LuaState) -> LuaResult<u32> {
    let quest = active_dialog_quest_id(state)?;
    let count = {
        let sim = borrow_state(state)?;
        item_choice_count(&sim, quest).max(last_currency_choice(&sim, quest))
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_num_quest_log_choices(state: &mut LuaState) -> LuaResult<u32> {
    let quest = query_quest(state, 1)?;
    let include_currencies = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    // Forever QuestUtils.lua:1026 calls this one-arg form and reads each
    // slot as an item; the combined count is only for the `(questID, true)`
    // map call (Forever Mainline/QuestInfo.lua:633). Retail follows the same
    // contract.
    let count = {
        let sim = borrow_state(state)?;
        let items = item_choice_count(&sim, quest);
        if include_currencies {
            items.max(last_currency_choice(&sim, quest))
        } else {
            items
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

// R88h240: these values are the legacy choice discriminants, not LootSlotType.
#[cfg(modern_retail_api)]
fn get_quest_log_choice_loot_type(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let Some(quest) = query_quest(state, 2)? else {
        return Ok(0);
    };
    let loot_type = choice_loot_type(&*borrow_state(state)?, quest, slot);
    let Some(loot_type) = loot_type else {
        return Ok(0);
    };
    state.push(Val::Num(loot_type));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn choice_loot_type(sim: &SimState, quest: i32, slot: u32) -> Option<f64> {
    if sim
        .quest_log_entries
        .currency_reward_choices
        .contains_key(&(quest, slot))
    {
        return Some(1.0);
    }
    let entry = log_entry(sim, Some(quest))?;
    entry.reward_row("choice", slot as usize).map(|_| 0.0)
}

/// A one-based row index; a negative number selects no row.
fn row_index(state: &LuaState, arg: i32) -> LuaResult<usize> {
    Ok(usize::try_from(i32::from_stack(state, arg)?).unwrap_or(0))
}

fn get_quest_log_choice_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = row_index(state, 1)?;
    let quest = query_quest(state, 2)?;
    let row = log_entry(&*borrow_state(state)?, quest)
        .and_then(|entry| entry.reward_row("choice", index))
        .cloned();
    push_reward_row(state, row)
}

fn push_item_link(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<u32> {
    let Some(item_id) = item_id else {
        return Ok(0);
    };
    let Some(link) = quest_item_link(state, item_id)? else {
        return Ok(0);
    };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn reward_item_link(state: &mut LuaState, quest: Option<i32>, selector: &str) -> LuaResult<u32> {
    let index = row_index(state, 2)?;
    let item_id = match quest {
        Some(quest) => quest_item_id(state, quest, selector, index)?,
        None => None,
    };
    push_item_link(state, item_id)
}

// Retail keeps the shared formatter (including its fixed 80:70 payload).
// Forever newly exposes this link here, so take link_level from player
// state instead of inventing values; request_context stays the shared
// payload's fixed 70.
fn quest_item_link(state: &LuaState, item_id: u32) -> LuaResult<Option<String>> {
    let sim = borrow_state(state)?;
    if cfg!(feature = "client-wowforever") {
        let fields = forever_link_fields(sim.player.level);
        return Ok(crate::c_api::item_spell::item_link_with_fields(
            &sim, item_id, &fields,
        ));
    }
    Ok(crate::c_api::item_spell::item_link_for_id(&sim, item_id))
}

fn forever_link_fields(level: i32) -> [i64; 18] {
    let mut fields = [0; 18];
    fields[7] = i64::from(level);
    fields[8] = 70;
    fields
}

fn get_quest_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)?.to_ascii_lowercase();
    if selector == "required" {
        let index = row_index(state, 2)?;
        let item_id = crate::c_api::quest_objectives::required_item(&*borrow_state(state)?, index)
            .and_then(|item| item.item_id);
        return push_item_link(state, item_id);
    }
    let quest = dialog_row_quest_id(state, &selector)?;
    reward_item_link(state, quest, &selector)
}

fn get_quest_log_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)?.to_ascii_lowercase();
    let quest = query_quest(state, 3)?;
    reward_item_link(state, quest, &selector)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Forever: selected Mainline/QuestInfo.lua:526 passes the reward ordinal.
    LuaApiMut::register_function(lua, "GetQuestItemLink", get_quest_item_link)?;
    LuaApiMut::register_function(lua, "GetNumQuestChoices", get_num_quest_choices)?;
    LuaApiMut::register_function(lua, "GetNumQuestLogChoices", get_num_quest_log_choices)?;
    LuaApiMut::register_function(lua, "GetQuestLogChoiceInfo", get_quest_log_choice_info)?;
    LuaApiMut::register_function(lua, "GetQuestLogItemLink", get_quest_log_item_link)?;
    #[cfg(modern_retail_api)]
    register_modern_reads(lua)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_modern_reads(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetQuestLogRewardXP", get_quest_log_reward_xp)?;
    #[cfg(feature = "client-wowforever")]
    LuaApiMut::register_function(
        lua,
        "GetQuestPortraitGiver",
        crate::c_api::c_quest_log::portrait::get_offer_portrait,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetQuestLogChoiceInfoLootType",
        get_quest_log_choice_loot_type,
    )?;
    crate::c_api::c_quest_offer::choices::register_legacy_reads(lua)
}

// Both pinned QuestUtils.lua consumers read total and base XP. INFERRED:
// nil uses the sibling reward query's selection, and a miss gives (0, 0).
#[cfg(modern_retail_api)]
fn get_quest_log_reward_xp(state: &mut LuaState) -> LuaResult<u32> {
    let quest = query_quest(state, 1)?;
    let (total, base) = {
        let sim = borrow_state(state)?;
        quest
            .and_then(|id| sim.quest_log_entries.reward_xp.get(&id).copied())
            .unwrap_or_default()
    };
    state.push(Val::Num(f64::from(total)));
    state.push(Val::Num(f64::from(base)));
    Ok(2)
}

#[cfg(modern_retail_api)]
pub(crate) fn register_xp_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetQuestRewardXP", supply_quest_reward_xp)
}

#[cfg(modern_retail_api)]
fn supply_quest_reward_xp(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let total = u32::from_stack(state, 2)?;
    let base = u32::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .quest_log_entries
        .reward_xp
        .insert(quest, (total, base));
    Ok(0)
}
