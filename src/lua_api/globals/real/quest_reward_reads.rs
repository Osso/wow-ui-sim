//! Legacy quest reward item reads and the Forever offer portrait.
//! `QuestUtils_GetBestQualityItemRewardIndex` selects an item from supplied rows;
//! `QuestInfo.lua` and `QuestFrameTemplates.xml` consume the item links.
//! INFERRED (R-ag10-18): empty indices or missing item identity return no values.

use crate::c_api::c_tooltip_info_item_sources::{active_dialog_quest_id, quest_item_id};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::globals::quest_surface::push_quest_reward_item;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::state::QuestRewardItem;
use crate::lua_bridge::{FromStack, TableBuilder};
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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn choice_rows(state: &LuaState, quest: Option<i32>) -> LuaResult<Vec<QuestRewardItem>> {
    Ok(borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|row| Some(row.quest_id) == quest)
        .map(|row| row.reward_choices.clone())
        .unwrap_or_default())
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_num_quest_log_choices(state: &mut LuaState) -> LuaResult<u32> {
    let quest = query_quest(state, 1)?;
    let include_currencies = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let item_count = choice_rows(state, quest)?.len();
    // Forever QuestUtils.lua:1026 calls this one-arg form and reads each
    // slot as an item; the combined count is only for the `(questID, true)`
    // map call (Forever Mainline/QuestInfo.lua:633). Retail follows the same
    // contract.
    let count = if include_currencies {
        let currency_index = last_currency_choice(&*borrow_state(state)?, quest);
        item_count.max(currency_index)
    } else {
        item_count
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn last_currency_choice(sim: &crate::lua_api::SimState, quest: Option<i32>) -> usize {
    sim.quest_log_entries
        .currency_reward_choices
        .keys()
        .filter(|(id, _)| Some(*id) == quest)
        .map(|(_, slot)| *slot as usize)
        .max()
        .unwrap_or_default()
}

// R88h240: these values are the legacy choice discriminants, not LootSlotType.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn choice_loot_type(sim: &crate::lua_api::SimState, quest: i32, slot: u32) -> Option<f64> {
    let index = slot.checked_sub(1)? as usize;
    let log = &sim.quest_log_entries;
    if log.currency_reward_choices.contains_key(&(quest, slot)) {
        return Some(1.0);
    }
    let entry = log.entries.iter().find(|entry| entry.quest_id == quest)?;
    entry.reward_choices.get(index).map(|_| 0.0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_quest_log_choice_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = index(state, 1)? else {
        return Ok(0);
    };
    let row = choice_rows(state, query_quest(state, 2)?)?
        .get(index)
        .cloned();
    let item_id = row.as_ref().and_then(|row| row.item_id);
    let count = push_quest_reward_item(state, row)?;
    if count == 0 {
        return Ok(0);
    }
    state.push(item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(count + 1)
}

fn index(state: &LuaState, arg: i32) -> LuaResult<Option<usize>> {
    Ok(i32::from_stack(state, arg)?
        .checked_sub(1)
        .and_then(|i| usize::try_from(i).ok()))
}

fn item_link(state: &mut LuaState, quest: Option<i32>) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)?.to_ascii_lowercase();
    let (Some(quest), Some(index)) = (quest, index(state, 2)?) else {
        return Ok(0);
    };
    let Some(item_id) = quest_item_id(state, quest, &selector, index)? else {
        return Ok(0);
    };
    // Retail keeps the shared formatter (including its fixed 80:70 payload).
    // Forever newly exposes this link here, so take link_level from player
    // state instead of inventing values; request_context stays the shared
    // payload's fixed 70.
    let link = if cfg!(feature = "client-wowforever") {
        let level = borrow_state(state)?.player.level;
        crate::c_api::item_spell::item_link_with_fields(
            item_id,
            &[
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                i64::from(level),
                70,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ],
        )
    } else {
        crate::c_api::item_spell::item_link_for_id(item_id)
    };
    let Some(link) = link else { return Ok(0) };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn get_quest_item_link(state: &mut LuaState) -> LuaResult<u32> {
    item_link(state, active_dialog_quest_id(state)?)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_quest_log_item_link(state: &mut LuaState) -> LuaResult<u32> {
    item_link(state, query_quest(state, 3)?)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetQuestLogRewardXP", get_quest_log_reward_xp)?;
    // Forever: selected Mainline/QuestInfo.lua:526 passes the reward ordinal.
    LuaApiMut::register_function(lua, "GetQuestItemLink", get_quest_item_link)?;
    #[cfg(feature = "client-wowforever")]
    LuaApiMut::register_function(
        lua,
        "GetQuestPortraitGiver",
        crate::c_api::c_quest_log::portrait::get_offer_portrait,
    )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    register_quest_log_reward_reads(lua)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    crate::c_api::c_quest_offer::choices::register_legacy_reads(lua)?;
    Ok(())
}

// Both pinned QuestUtils.lua consumers read total and base XP. INFERRED:
// nil uses the sibling reward query's selection, and a miss gives (0, 0).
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

pub(crate) fn register_xp_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetQuestRewardXP", supply_quest_reward_xp)
}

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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn register_quest_log_reward_reads(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumQuestLogChoices", get_num_quest_log_choices)?;
    LuaApiMut::register_function(lua, "GetQuestLogChoiceInfo", get_quest_log_choice_info)?;
    LuaApiMut::register_function(
        lua,
        "GetQuestLogChoiceInfoLootType",
        get_quest_log_choice_loot_type,
    )?;
    LuaApiMut::register_function(lua, "GetQuestLogItemLink", get_quest_log_item_link)
}
