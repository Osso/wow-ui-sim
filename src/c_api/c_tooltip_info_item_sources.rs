//! Item tooltip getters backed by supplied quest and guild-bank state.
//! `TooltipInfoDocumentation.lua:304–317, 762–775, 798–813` declare the getters.
//! Quest row-to-item mapping follows FrameXML consumers by inference.

use crate::c_api::quest_readiness::active_dialog_quest_id;
use crate::c_api::tooltip_getter_args::{
    one_based_index, optional_bool, optional_signed, slot_number,
};
use crate::items::ItemInfo;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    tooltip_for_item_context, tooltip_for_quest_item,
};
use crate::lua_api::globals::real::quest_reward_reads::quest_item_id;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;
use sim_items::c_api::c_tooltip_info_item_sources::GUILD_BANK_USAGE;
use sim_items::c_api::c_tooltip_info_item_sources::QUEST_ITEM_USAGE;
use sim_items::c_api::c_tooltip_info_item_sources::QUEST_LOG_ITEM_USAGE;
use sim_items::c_api::c_tooltip_info_item_sources::required_item_id;

pub(crate) fn get_quest_item(state: &mut LuaState) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)
        .map_err(|_| usage_error(state, 1, QUEST_ITEM_USAGE))?
        .to_ascii_lowercase();
    let index = one_based_index(state, 2, QUEST_ITEM_USAGE)?;
    let _allow_collection_text = optional_bool(state, 3, QUEST_ITEM_USAGE)?;
    let Some(index) = index else { return Ok(0) };
    if selector == "required" {
        let Some(item_id) = required_item_id(state, index)? else {
            return Ok(0);
        };
        return publish_item_tooltip(state, item_id, tooltip_for_quest_item);
    }
    let Some(quest_id) = active_dialog_quest_id(state)? else {
        return Ok(0);
    };
    let Some(item_id) = quest_item_id(state, quest_id, &selector, index + 1)? else {
        return Ok(0);
    };
    publish_item_tooltip(state, item_id, tooltip_for_quest_item)
}

pub(crate) fn get_quest_log_item(state: &mut LuaState) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)
        .map_err(|_| usage_error(state, 1, QUEST_LOG_ITEM_USAGE))?
        .to_ascii_lowercase();
    let index = one_based_index(state, 2, QUEST_LOG_ITEM_USAGE)?;
    let requested_quest = optional_signed(state, 3, QUEST_LOG_ITEM_USAGE)?;
    let _allow_collection_text = optional_bool(state, 4, QUEST_LOG_ITEM_USAGE)?;
    let Some(index) = index else { return Ok(0) };
    let quest_id = match requested_quest {
        Some(id) => Some(id),
        None => borrow_state(state)?
            .selected_quest_log_id
            .and_then(|id| i32::try_from(id).ok()),
    };
    let Some(quest_id) = quest_id.filter(|id| *id > 0) else {
        return Ok(0);
    };
    let Some(item_id) = quest_item_id(state, quest_id, &selector, index + 1)? else {
        return Ok(0);
    };
    publish_item_tooltip(state, item_id, tooltip_for_quest_item)
}

pub(crate) fn get_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    let tab = slot_number(state, 1, GUILD_BANK_USAGE)?;
    let slot = slot_number(state, 2, GUILD_BANK_USAGE)?;
    let item_id = borrow_state(state)?
        .guild_bank_items
        .get(&(tab, slot))
        .map(|item| item.item_id);
    let Some(item_id) = item_id else { return Ok(0) };
    publish_item_tooltip(state, item_id, |state, item_id, item| {
        tooltip_for_item_context(state, item_id, Some(item))
    })
}

fn publish_item_tooltip(
    state: &mut LuaState,
    item_id: u32,
    build: fn(&mut LuaState, u32, &ItemInfo) -> Val,
) -> LuaResult<u32> {
    let Some(item) = borrow_state(state)?.item_info(item_id) else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let tooltip = build(state, item_id, item);
    state.push(tooltip);
    Ok(1)
}
