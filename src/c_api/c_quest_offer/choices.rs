//! Single offer choice order, including item and currency rows.
use crate::c_api::c_tooltip_info_item_sources::active_dialog_quest_id;
use crate::c_api::quest_reward_currencies::read_indexed_currency;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

pub(crate) fn register_legacy_reads(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumQuestChoices", count_choices)?;
    LuaApiMut::register_function(lua, "GetQuestItemInfoLootType", choice_loot_type)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_QuestOffer")?;
    // Forever QuestOfferDocumentation.lua:45–57.
    table_set_rust_fn_static(
        state,
        namespace,
        "GetQuestRewardCurrencyInfo",
        read_reward_currency,
    )
}

fn count_choices(state: &mut LuaState) -> LuaResult<u32> {
    let count = match active_dialog_quest_id(state)? {
        Some(id) => {
            let sim = borrow_state(state)?;
            let log = &sim.quest_log_entries;
            let items = log
                .entries
                .iter()
                .find(|entry| entry.quest_id == id)
                .map_or(0, |entry| entry.reward_choices.len());
            let currencies = log
                .currency_reward_choices
                .keys()
                .filter_map(|&(qid, index)| (qid == id).then_some(index as usize));
            currencies.max().unwrap_or(0).max(items)
        }
        None => 0,
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn choice_loot_type(state: &mut LuaState) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let mut currency = false;
    if selector == "choice"
        && let Some(id) = active_dialog_quest_id(state)?
    {
        currency = borrow_state(state)?
            .quest_log_entries
            .currency_reward_choices
            .contains_key(&(id, index));
    }
    // Mainline/QuestInfo.lua:781–797 selects item (0) or currency (1).
    state.push(Val::Num(f64::from(u8::from(currency))));
    Ok(1)
}

fn read_reward_currency(state: &mut LuaState) -> LuaResult<u32> {
    let selector = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let mut value = Val::Nil;
    if matches!(selector.as_str(), "choice" | "reward")
        && let Some(id) = active_dialog_quest_id(state)?
        && let Some((row, icon, quality)) =
            read_indexed_currency(state, id, index, selector == "choice")?
    {
        value = crate::c_api::quest_reward_currencies::build_indexed_currency(
            state, &row, icon, quality,
        );
    }
    state.push(value);
    Ok(1)
}

pub(crate) fn read_choice_item(state: &mut LuaState, index: usize) -> LuaResult<u32> {
    let Some(id) = active_dialog_quest_id(state)? else {
        return Ok(0);
    };
    let row = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == id)
        .and_then(|entry| entry.reward_choices.get(index - 1))
        .cloned();
    let item_id = row.as_ref().and_then(|row| row.item_id);
    let count = crate::lua_api::globals::quest_surface::push_quest_reward_item(state, row)?;
    if count == 0 {
        return Ok(0);
    }
    state.push(item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(count + 1)
}
