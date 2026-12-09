//! Single offer choice order, including item and currency rows.
use crate::c_api::c_tooltip_info_item_sources::active_dialog_quest_id;
use crate::c_api::quest_reward_currencies::read_indexed_currency;
#[cfg(feature = "client-wowforever")]
use crate::lua_api::globals::currency_data::forever_scales_currency_rewards;
use crate::lua_api::methods::borrow_state;
#[cfg(feature = "client-wowforever")]
use crate::lua_api::methods::{create_string, create_table, table_set};
#[cfg(feature = "client-wowforever")]
use crate::lua_api::state::QuestRewardCurrency;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

pub(crate) fn register_legacy_reads(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumQuestChoices", count_choices)?;
    LuaApiMut::register_function(lua, "GetQuestItemInfoLootType", choice_loot_type)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_QuestOffer")?;
    // Retail and Forever QuestOfferDocumentation.lua:45–57.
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
    // VERIFIED 70707: only the fixed branch has four addressable slots.
    const FIXED_REWARD_SLOTS: i32 = 4;
    let selector = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let choice = selector == "choice";
    let fixed = selector == "reward" && (1..=FIXED_REWARD_SLOTS).contains(&index);
    let value = if (choice || fixed)
        && let Some(id) = active_dialog_quest_id(state)?
        && let Some((row, icon, quality)) = read_indexed_currency(state, id, index, choice)?
    {
        #[cfg(feature = "client-wowforever")]
        let result = build_offer_currency(state, &row, icon, quality);
        #[cfg(feature = "client-retail")]
        let result = crate::c_api::quest_reward_currencies::build_indexed_currency(
            state, &row, icon, quality,
        );
        result
    } else {
        Val::Nil
    };
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn build_offer_currency(
    state: &mut LuaState,
    row: &QuestRewardCurrency,
    icon: u32,
    quality: i32,
) -> Val {
    let table = create_table(state);
    let name = create_string(state, &row.name);
    let texture = if icon == 0 {
        Val::Nil
    } else {
        Val::Num(f64::from(icon as i32))
    };
    table_set(state, table, "name", name);
    table_set(state, table, "texture", texture);
    table_set(
        state,
        table,
        "currencyID",
        Val::Num(f64::from(row.currency_id)),
    );
    table_set(state, table, "quality", Val::Num(f64::from(quality as u32)));
    write_offer_amounts(state, table, row);
    table
}

#[cfg(feature = "client-wowforever")]
fn write_offer_amounts(state: &mut LuaState, table: Val, row: &QuestRewardCurrency) {
    let total = row.total_reward_amount;
    let base = row.base_reward_amount.unwrap_or(total);
    let bonus = total.wrapping_sub(base);
    let scaled = forever_scales_currency_rewards(row.currency_id);
    for (field, amount) in [
        ("baseRewardAmount", base),
        ("bonusRewardAmount", bonus),
        ("totalRewardAmount", total),
    ] {
        let amount = if scaled { amount / 100 } else { amount };
        table_set(state, table, field, Val::Num(f64::from(amount as u32)));
    }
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
