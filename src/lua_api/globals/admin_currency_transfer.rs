//! A_Admin inputs for the account-currency transfer model.

use crate::c_api::currency_list::{CurrencyAccountSource, CurrencyTransferRules};
use crate::lua_api::methods::{borrow_state_mut, table_get};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder
        .set_function(
            "CompleteAccountCurrencyData",
            complete_account_currency_data,
        )?
        .set_function(
            "SetCurrencyTransferInProgress",
            set_currency_transfer_in_progress,
        )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let builder = builder.set_function(
        "SetCurrencyTransferHistory",
        crate::c_api::item_spell::set_history,
    )?;
    builder
        .set_function(
            "SetAccountCharacterCurrencyData",
            set_account_character_currency_data,
        )?
        .set_function(
            "SetAccountCurrencyTransferEnabled",
            set_currency_transfer_enabled,
        )?
        .set_function("SetCurrencyTransferRules", set_currency_transfer_rules)
}

#[cfg(feature = "client-wowforever")]
fn set_currency_transfer_in_progress(state: &mut LuaState) -> LuaResult<u32> {
    let active = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.currency_transfer_in_progress = active;
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn complete_account_currency_data(state: &mut LuaState) -> LuaResult<u32> {
    let rows = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        account_currency_rows(&sim)
    };
    borrow_state_mut(state)?
        .currency_list
        .complete_account_request(rows);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "ACCOUNT_CHARACTER_CURRENCY_DATA_RECEIVED",
        &[],
    )?;
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn account_currency_rows(
    sim: &crate::lua_api::state::SimState,
) -> Vec<crate::lua_api::globals::currency_data::CurrencyEntry> {
    use crate::lua_api::globals::currency_data;
    let mut ids: Vec<_> = sim
        .currency_list
        .account_currency_sources
        .iter()
        .filter(|(id, sources)| {
            currency_data::get_currency_by_id(**id).is_none()
                && sim.currency_info.contains_key(*id)
                && sources.iter().any(|source| source.quantity > 0)
                && sim_data::currency_transfer::get(**id).is_some_and(|(_, _, rate)| rate > 0.0)
        })
        .map(|(&id, _)| id)
        .collect();
    ids.sort_unstable();
    ids.into_iter()
        .map(|id| account_currency_row(&sim.currency_info[&id]))
        .collect()
}

#[cfg(feature = "client-wowforever")]
fn account_currency_row(
    info: &crate::lua_api::state::CurrencyInfo,
) -> crate::lua_api::globals::currency_data::CurrencyEntry {
    crate::lua_api::globals::currency_data::CurrencyEntry {
        currency_id: info.currency_id,
        name: "",
        quantity: info.quantity,
        max_quantity: info.max_quantity,
        icon_file_id: info.icon_file_id,
        quality: info.quality,
        is_header: false,
        is_header_expanded: false,
        depth: 0,
        is_discovered: info.quantity > 0,
        is_show_in_backpack: info.is_show_in_backpack,
    }
}

fn set_account_character_currency_data(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    if currency_id <= 0 {
        return Err(runtime_error(
            "SetAccountCharacterCurrencyData: currencyID must be positive",
        ));
    }
    let sources = read_account_character_sources(state, stack_val(state, 2))?;
    borrow_state_mut(state)?
        .currency_list
        .account_currency_sources
        .insert(currency_id, sources);
    Ok(0)
}

fn read_account_character_sources(
    state: &mut LuaState,
    value: Val,
) -> LuaResult<Vec<CurrencyAccountSource>> {
    let Val::Table(table_ref) = value else {
        return Err(runtime_error(
            "SetAccountCharacterCurrencyData: sources must be a table",
        ));
    };
    let entries = state
        .gc
        .tables
        .get(table_ref)
        .ok_or_else(|| runtime_error("SetAccountCharacterCurrencyData: sources table unavailable"))?
        .array_slice()
        .to_vec();
    entries
        .into_iter()
        .map(|entry| read_account_character_source(state, entry))
        .collect()
}

fn read_account_character_source(
    state: &mut LuaState,
    value: Val,
) -> LuaResult<CurrencyAccountSource> {
    if !matches!(value, Val::Table(_)) {
        return Err(runtime_error(
            "SetAccountCharacterCurrencyData: each source must be a table",
        ));
    }
    let character_guid: String = read_field(state, value, "characterGUID")?;
    if character_guid.is_empty() {
        return Err(runtime_error(
            "SetAccountCharacterCurrencyData: characterGUID must not be empty",
        ));
    }
    Ok(CurrencyAccountSource {
        character_guid,
        character_name: read_field(state, value, "characterName")?,
        full_character_name: read_field(state, value, "fullCharacterName")?,
        quantity: read_account_character_quantity(state, value)?,
    })
}

fn read_account_character_quantity(state: &mut LuaState, value: Val) -> LuaResult<u64> {
    let quantity = read_field::<f64>(state, value, "quantity")?;
    if !quantity.is_finite()
        || quantity < 0.0
        || quantity.fract() != 0.0
        || quantity >= u64::MAX as f64
    {
        return Err(runtime_error(
            "SetAccountCharacterCurrencyData: quantity must be a nonnegative integer",
        ));
    }
    Ok(quantity as u64)
}

fn set_currency_transfer_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.currency_list.server_enabled = enabled;
    Ok(0)
}

fn set_currency_transfer_rules(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    if currency_id <= 0 {
        return Err(runtime_error(
            "SetCurrencyTransferRules: currencyID must be positive",
        ));
    }
    let rules = read_currency_transfer_rules(state, stack_val(state, 2))?;
    borrow_state_mut(state)?
        .currency_list
        .transfer_rules
        .insert(currency_id, rules);
    Ok(0)
}

fn read_currency_transfer_rules(
    state: &mut LuaState,
    value: Val,
) -> LuaResult<CurrencyTransferRules> {
    if !matches!(value, Val::Table(_)) {
        return Err(runtime_error(
            "SetCurrencyTransferRules: rules must be a table",
        ));
    }
    Ok(CurrencyTransferRules {
        faction_key_0: read_optional_bool(state, value, "faction_key_0")?,
        faction_key_1: read_optional_bool(state, value, "faction_key_1")?,
        award_condition_met: read_optional_bool(state, value, "award_condition_met")?,
        quantity_cap_reached: read_optional_bool(state, value, "quantity_cap_reached")?,
        weekly_cap_reached: read_optional_bool(state, value, "weekly_cap_reached")?,
    })
}

fn read_optional_bool(state: &mut LuaState, table: Val, key: &str) -> LuaResult<Option<bool>> {
    match table_get(state, table, key) {
        Val::Nil => Ok(None),
        Val::Bool(value) => Ok(Some(value)),
        _ => Err(runtime_error(format!(
            "SetCurrencyTransferRules: {key} must be a boolean or nil",
        ))),
    }
}

fn read_field<T: FromStack>(state: &mut LuaState, table: Val, key: &str) -> LuaResult<T> {
    let value = table_get(state, table, key);
    let top = state.top;
    state.push(value);
    let result = T::from_stack(state, -1);
    state.top = top;
    result
}
