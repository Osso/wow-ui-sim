//! Legacy quest reward item reads and dialog offer classification.
//! `QuestUtils_GetBestQualityItemRewardIndex` selects an item from supplied rows;
//! `QuestInfo.lua` and `QuestFrameTemplates.xml` consume the item links.
//! INFERRED (R-ag10-18): empty indices or missing item identity return no values.

use crate::c_api::c_tooltip_info_item_sources::{active_dialog_quest_id, quest_item_id};
#[cfg(feature = "client-retail")]
use crate::lua_api::globals::quest_surface::push_quest_reward_item;
use crate::lua_api::methods::{borrow_state, create_string};
#[cfg(feature = "client-retail")]
use crate::lua_api::state::QuestRewardItem;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[cfg(feature = "client-retail")]
fn selected_quest(state: &LuaState) -> LuaResult<Option<i32>> {
    Ok(borrow_state(state)?
        .selected_quest_log_id
        .and_then(|id| i32::try_from(id).ok()))
}

#[cfg(feature = "client-retail")]
fn query_quest(state: &LuaState, arg: i32) -> LuaResult<Option<i32>> {
    Ok(Option::<i32>::from_stack(state, arg)?.or(selected_quest(state)?))
}

#[cfg(feature = "client-retail")]
fn choice_rows(state: &LuaState, quest: Option<i32>) -> LuaResult<Vec<QuestRewardItem>> {
    Ok(borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|row| Some(row.quest_id) == quest)
        .map(|row| row.reward_choices.clone())
        .unwrap_or_default())
}

#[cfg(feature = "client-retail")]
fn get_num_quest_log_choices(state: &mut LuaState) -> LuaResult<u32> {
    let count = choice_rows(state, query_quest(state, 1)?)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn get_num_quest_choices(state: &mut LuaState) -> LuaResult<u32> {
    let count = choice_rows(state, active_dialog_quest_id(state)?)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "client-retail")]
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
    let link = quest_item_id(state, quest, &selector, index)?
        .and_then(crate::c_api::item_spell::item_link_for_id);
    let Some(link) = link else { return Ok(0) };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn get_quest_item_link(state: &mut LuaState) -> LuaResult<u32> {
    item_link(state, active_dialog_quest_id(state)?)
}

#[cfg(feature = "client-retail")]
fn get_quest_log_item_link(state: &mut LuaState) -> LuaResult<u32> {
    item_link(state, query_quest(state, 3)?)
}

// R88h132: native adventure map classification is a flag. INFERRED:
// Mainline/QuestFrame.lua:55 also reads two flags for automatic area offers.
#[cfg(feature = "client-wowforever")]
fn selected_offer_flag(
    state: &mut LuaState,
    flag: impl FnOnce(
        &crate::c_api::c_quest_log::offer_classification::QuestOfferClassification,
    ) -> bool,
) -> LuaResult<u32> {
    let present = {
        let sim = borrow_state(state)?;
        sim.pending_quest_offer
            .as_ref()
            .and_then(|offer| {
                sim.quest_log_entries
                    .offer_classifications
                    .get(&offer.quest_id)
            })
            .is_some_and(flag)
    };
    state.push(Val::Bool(present));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn register_quest_offer_flags(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "QuestIsFromAdventureMap", |state| {
        selected_offer_flag(state, |row| row.from_adventure_map)
    })?;
    LuaApiMut::register_function(lua, "QuestGetAutoAccept", |state| {
        selected_offer_flag(state, |row| row.auto_accept)
    })?;
    LuaApiMut::register_function(lua, "QuestIsFromAreaTrigger", |state| {
        selected_offer_flag(state, |row| row.from_area_trigger)
    })
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Forever: selected Mainline/QuestInfo.lua:526 passes the reward ordinal.
    LuaApiMut::register_function(lua, "GetQuestItemLink", get_quest_item_link)?;
    #[cfg(feature = "client-wowforever")]
    {
        register_quest_offer_flags(lua)?;
        LuaApiMut::register_function(
            lua,
            "GetQuestPortraitGiver",
            crate::c_api::c_quest_log::portrait::get_offer_portrait,
        )?;
    }
    #[cfg(feature = "client-retail")]
    register_quest_log_reward_reads(lua)?;
    Ok(())
}

#[cfg(feature = "client-retail")]
fn register_quest_log_reward_reads(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumQuestLogChoices", get_num_quest_log_choices)?;
    LuaApiMut::register_function(lua, "GetNumQuestChoices", get_num_quest_choices)?;
    LuaApiMut::register_function(lua, "GetQuestLogChoiceInfo", get_quest_log_choice_info)?;
    LuaApiMut::register_function(lua, "GetQuestLogItemLink", get_quest_log_item_link)
}
