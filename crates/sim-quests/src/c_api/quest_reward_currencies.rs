//! Shared rich-state reward currency projection for the two quest namespaces.

use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !super::quest_objectives::ENABLED && ACTIVE != ClientProfile::Ptr {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_QuestInfoSystem")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetQuestRewardCurrencies",
        get_quest_reward_currencies,
    )?;
    if ACTIVE.shares_retail_12_api() {
        // Retail/Forever QuestInfoSystemDocumentation.lua:121-133.
        table_set_rust_fn_static(
            state,
            namespace,
            "HasQuestRewardCurrencies",
            has_reward_currencies,
        )?;
    }
    Ok(())
}

// QuestInfoSystemDocumentation.lua:58-72 permits nil and no result;
// unlike C_QuestLog's required ID. Nil uses this simulator's selected context.
fn get_quest_reward_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let Some(quest_id) = read_quest_id(state)? else {
        return Ok(0);
    };
    push_currency_rewards(state, quest_id)
}

fn has_reward_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = read_quest_id(state)?;
    let has_rewards = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .any(|entry| Some(entry.quest_id) == quest_id && !entry.currency_rewards.is_empty());
    state.push(Val::Bool(has_rewards));
    Ok(1)
}

fn read_quest_id(state: &LuaState) -> LuaResult<Option<i32>> {
    let original = unwrap_secret(state, stack_val(state, 1))?;
    let quest_id = match original {
        Val::Nil => borrow_state(state)?
            .selected_quest_log_id
            .and_then(|id| i32::try_from(id).ok()),
        Val::Num(id)
            if id.is_finite() && id.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&id) =>
        {
            i32::try_from(id as u32).ok()
        }
        _ => {
            return Err(rilua::runtime_error(
                "C_QuestInfoSystem.GetQuestRewardCurrencies: questID must be a finite integral u32 number or nil",
            ));
        }
    };
    Ok(quest_id)
}

/// Both namespaces read and serialize the same supplied records.
pub(crate) fn push_currency_rewards(state: &mut LuaState, quest_id: i32) -> LuaResult<u32> {
    let currencies = {
        let sim = borrow_state(state)?;
        sim.quest_log_entries
            .entries
            .iter()
            .find(|entry| entry.quest_id == quest_id)
            .map(|entry| entry.currency_rewards.clone())
            .unwrap_or_default()
    };
    let list = create_table(state);
    let Val::Table(list_ref) = list else {
        return Ok(0);
    };
    for (index, currency) in currencies.iter().enumerate() {
        let entry = build_currency_reward_table(state, currency);
        if let Some(table) = state.gc.tables.get_mut(list_ref) {
            let _ = table.raw_set(Val::Num((index + 1) as f64), entry, &state.gc.string_arena);
        }
        state.gc.barrier_back(list_ref);
    }
    state.push(list);
    Ok(1)
}

pub(super) fn indexed_currency_reward(state: &mut LuaState) -> LuaResult<u32> {
    use super::helpers::read_untainted_signed32_argument;
    const USAGE: &str = "Usage: local questRewardCurrencyInfo = C_QuestLog.GetQuestRewardCurrencyInfo(questID, currencyIndex, isChoice)";
    let id = read_untainted_signed32_argument(state, 1, USAGE)?;
    let index = read_untainted_signed32_argument(state, 2, USAGE)?;
    let choice = bool::from_stack(state, 3)?;
    let reward = read_indexed_currency(state, id, index, choice)?;
    let value = reward.map_or(Val::Nil, |(row, icon, quality)| {
        build_indexed_currency(state, &row, icon, quality)
    });
    state.push(value);
    Ok(1)
}

use crate::lua_api::state::QuestRewardCurrency;

pub(crate) fn read_indexed_currency(
    state: &LuaState,
    id: i32,
    index: i32,
    choice: bool,
) -> LuaResult<Option<(QuestRewardCurrency, u32, i32)>> {
    if index < 1 {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    let log = &sim.quest_log_entries;
    let row = if choice {
        log.currency_reward_choices.get(&(id, index as u32))
    } else {
        log.entries
            .iter()
            .find(|entry| entry.quest_id == id)
            .and_then(|entry| entry.currency_rewards.get((index - 1) as usize))
    };
    Ok(row.and_then(|row| {
        let metadata = sim.currency_info.get(&row.currency_id)?;
        Some((row.clone(), metadata.icon_file_id, metadata.quality))
    }))
}

pub(super) fn build_indexed_currency(
    state: &mut LuaState,
    row: &QuestRewardCurrency,
    icon: u32,
    quality: i32,
) -> Val {
    let table = build_currency_reward_table(state, row);
    let total = f64::from(row.total_reward_amount);
    let base = row.base_reward_amount.map_or(total, f64::from);
    for (field, value) in [
        ("texture", f64::from(icon)),
        ("quality", f64::from(quality)),
        ("baseRewardAmount", base),
        ("bonusRewardAmount", total - base),
    ] {
        table_set(state, table, field, Val::Num(value));
    }
    table
}

fn build_currency_reward_table(
    state: &mut LuaState,
    currency: &crate::lua_api::state::QuestRewardCurrency,
) -> Val {
    let entry = create_table(state);
    let name = create_string(state, &currency.name);
    let texture = create_string(state, &currency.texture);
    table_set(
        state,
        entry,
        "currencyID",
        Val::Num(currency.currency_id as f64),
    );
    table_set(state, entry, "name", name);
    table_set(state, entry, "texture", texture);
    table_set(
        state,
        entry,
        "totalRewardAmount",
        Val::Num(currency.total_reward_amount as f64),
    );
    if let Some(base) = currency.base_reward_amount {
        table_set(state, entry, "baseRewardAmount", Val::Num(base as f64));
    }
    entry
}
