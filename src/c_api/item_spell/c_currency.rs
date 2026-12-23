use crate::c_api::ensure_namespace;
use crate::lua_api::globals::currency_data;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::table_set_num;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_capacity, table_set,
    table_set_static, val_to_string,
};
use crate::lua_api::state::CurrencyInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod categories;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod history;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod transfer;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use history::set_history;

const CURRENCY_INFO_METHODS: &[(&str, rilua::RustFn)] = &[
    // Retail and Forever CurrencyInfoDocumentation.lua:79–85,467–473,713–727.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("FetchCurrencyTransferTransactions", history::fetch),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("IsCurrencyTransferTransactionDataReady", history::ready),
    // Retail and Forever CurrencyInfoDocumentation.lua:520–530; local settlement INFERRED.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "RequestCurrencyFromAccountCharacter",
        transfer::request_transfer,
    ),
    // Retail/Forever CurrencyInfoDocumentation.lua:234-246.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetCurrencyIDFromLink", get_currency_id_from_link),
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    ("IsCurrencyTransferInProgress", query_transfer_activity),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "DoesCurrentFilterRequireAccountCurrencyData",
        currency_filter_requires_account_data,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetCurrencyFilter", get_currency_filter),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("SetCurrencyFilter", set_currency_filter),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "IsAccountCharacterCurrencyDataReady",
        account_currency_data_ready,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "RequestCurrencyDataForAccountCharacters",
        request_account_currency_data,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "IsAccountTransferableCurrency",
        is_account_transferable_currency,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("CanTransferCurrency", can_transfer_currency),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "FetchCurrencyDataFromAccountCharacters",
        fetch_currency_data_from_account_characters,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "GetMaxTransferableAmountFromQuantity",
        get_max_transferable_amount_from_quantity,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetCostToTransferCurrency", get_cost_to_transfer_currency),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("ExpandCurrencyList", expand_currency_list),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("SetCurrencyBackpack", set_currency_backpack),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("SetCurrencyBackpackByID", set_currency_backpack_by_id),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("SetCurrencyUnused", set_currency_unused),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("PickupCurrency", pickup_currency),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetPlayerCurrencyCategoryInfo", categories::get),
    #[cfg(feature = "client-wowforever")]
    ("IsCurrencyContainer", is_currency_container),
    ("GetCurrencyListSize", c_currency_get_list_size),
    ("GetCurrencyListInfo", c_currency_get_list_info),
    (
        "GetBackpackCurrencyInfo",
        c_currency_get_backpack_currency_info,
    ),
    ("GetBasicCurrencyInfo", c_currency_get_basic_currency_info),
    ("GetCoinIcon", c_currency_get_coin_icon),
    ("GetCoinText", c_currency_get_coin_text),
    ("GetCoinTextureString", c_currency_get_coin_texture_string),
    ("GetCurrencyInfo", c_currency_get_currency_info),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetCurrencyDescription", get_currency_description),
    (
        "GetCurrencyInfoFromLink",
        c_currency_get_currency_info_from_link,
    ),
    (
        "GetCurrencyContainerInfo",
        c_currency_get_currency_container_info,
    ),
    ("GetAzeriteCurrencyID", c_currency_get_azerite_currency_id),
    (
        "GetWarResourcesCurrencyID",
        c_currency_get_war_resources_currency_id,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "GetDragonIslesSuppliesCurrencyID",
        c_currency_get_dragon_isles_supplies_currency_id,
    ),
];
const CURRENCY_LIST_INFO_HASH_FIELDS: usize = if cfg!(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever"
)) {
    12
} else {
    9
};
const CURRENCY_INFO_HASH_FIELDS: usize = 24;
const CURRENCY_DISPLAY_INFO_HASH_FIELDS: usize = 6;
const GOLD_COIN_ICON_FILE_ID: i32 = 133784;
const SILVER_COIN_ICON_FILE_ID: i32 = 133785;
const COPPER_COIN_ICON_FILE_ID: i32 = 133786;

/// R88h314: search live currency IDs before invoking the cursor setter.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn pickup_currency(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    if !borrow_state(state)?
        .currency_list
        .contains_currency(currency_id)
    {
        return Ok(0);
    }
    let cursor = crate::lua_api::state::CursorInfo::Currency { currency_id };
    crate::lua_api::globals::real::cursor_model::place(state, cursor)?;
    Ok(0)
}

pub(super) fn register_c_currency_info(state: &mut LuaState) -> LuaResult<()> {
    crate::lua_api::globals::real::wrath_currency::register(state)?;
    let table_ref = ensure_namespace(state, "C_CurrencyInfo")?;
    for &(name, func) in CURRENCY_INFO_METHODS {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    register_currency_containers_and_links(state, table_ref)?;
    register_war_mode_queries(state, table_ref)?;
    #[cfg(feature = "client-mists")]
    table_set_rust_fn_static(
        state,
        state.global,
        "GetCurrencyListSize",
        c_currency_get_list_size,
    )?;
    Ok(())
}

fn register_currency_containers_and_links(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        // Retail CurrencyInfoDocumentation.lua:442-455.
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsCurrencyContainer",
            is_currency_container,
        )?;
    }
    register_currency_links(state, table_ref)
}

fn register_currency_links(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        // CurrencyInfoDocumentation.lua:312-326 (Retail, PTR, Forever) and
        // 117-128 (Mists, Era, Anniversary). Wrath pins no generated documentation.
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetCurrencyListLink",
            c_currency_get_list_link,
        )?;
    }
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    {
        // CurrencyInfoDocumentation.lua:281-296 (Retail and PTR) and the Forever
        // 1.60.1 cache. Mists, Era and Anniversary pin no declaration, so the
        // member stays unpublished there.
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetCurrencyLink",
            c_currency_get_currency_link,
        )?;
    }
    Ok(())
}

fn register_war_mode_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            table_ref,
            "DoesWarModeBonusApply",
            query_currency_war_mode_bonus,
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetFactionGrantedByCurrency",
            query_currency_faction_grant,
        )?;
    }
    Ok(())
}

fn read_container_integer(state: &LuaState, index: i32) -> LuaResult<i32> {
    let value = stack_val(state, index);
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.trim().parse().ok()),
        _ => None,
    }
    .ok_or_else(|| rilua::runtime_error("IsCurrencyContainer expects two numeric arguments"))?;
    if !number.is_finite() || number < i32::MIN as f64 || number > i32::MAX as f64 {
        return Err(rilua::runtime_error(
            "IsCurrencyContainer argument out of range",
        ));
    }
    Ok(number as i32)
}

fn is_currency_container(state: &mut LuaState) -> LuaResult<u32> {
    let currency = read_container_integer(state, 1)?;
    let quantity = read_container_integer(state, 2)?;
    let rows = sim_data::currency_containers::CURRENCY_CONTAINERS;
    let first = rows.partition_point(|row| row.0 < currency);
    let found = rows[first..]
        .iter()
        .take_while(|row| row.0 == currency)
        .any(|&(_, min, max)| quantity >= min && (max == 0 || quantity <= max));
    state.push(Val::Bool(found));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn query_transfer_activity(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.currency_transfer_in_progress;
    state.push(Val::Bool(active));
    Ok(1)
}

fn query_currency_war_mode_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    // Authenticate before type validation or lookup without declassifying the input.
    #[cfg(feature = "retail-12-1-0")]
    let value = rilua::table_security::unwrap_secret(state, value)?;
    let currency_id = crate::c_api::helpers::validate_supplied_relation_id(
        value,
        "C_CurrencyInfo.DoesWarModeBonusApply: currencyID must be a number",
    )?;
    let (applies, once) = {
        let sim = borrow_state(state)?;
        currency_id
            .and_then(|id| sim.currency_war_mode_bonus.get(&id))
            .copied()
            .unwrap_or((None, None))
    };
    state.push(applies.map_or(Val::Nil, Val::Bool));
    state.push(once.map_or(Val::Nil, Val::Bool));
    Ok(2)
}

fn query_currency_faction_grant(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    #[cfg(feature = "retail-12-1-0")]
    let value = rilua::table_security::unwrap_secret(state, value)?;
    let currency_id = crate::c_api::helpers::validate_supplied_relation_id(
        value,
        "C_CurrencyInfo.GetFactionGrantedByCurrency: currencyID must be a number",
    )?;
    let faction_id = {
        let sim = borrow_state(state)?;
        currency_id.and_then(|id| sim.currency_faction_grants.get(&id).copied())
    };
    state.push(faction_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

// Retail CurrencyInfoDocumentation.lua:10-24, 463-475.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_account_transferable_currency(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let transferable =
        sim_data::currency_transfer::get(id).is_some_and(|(_, _, percentage)| percentage > 0.0);
    state.push(Val::Bool(transferable));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn can_transfer_currency(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let reason = {
        let sim = borrow_state(state)?;
        currency_transfer_rejection(&sim, id)?
    };
    state.push(Val::Bool(reason.is_none()));
    state.push(
        reason
            .flatten()
            .map_or(Val::Nil, |value| Val::Num(f64::from(value))),
    );
    Ok(2)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_transfer_rejection(
    sim: &crate::lua_api::state::SimState,
    id: i32,
) -> LuaResult<Option<Option<i32>>> {
    if let Some(reason) = currency_transfer_context_rejection(sim) {
        return Ok(Some(reason));
    }
    let Some((flags, category, percentage)) = sim_data::currency_transfer::get(id) else {
        return Ok(Some(Some(5)));
    };
    if percentage <= 0.0 || percentage.is_nan() || category & 12 != 0 {
        return Ok(Some(Some(5)));
    }
    let list = &sim.currency_list;
    let rules = list
        .transfer_rules
        .get(&id)
        .ok_or_else(|| rilua::runtime_error("currency transfer eligibility not modeled"))?;
    if let Some(reason) = currency_transfer_rules_rejection(rules, flags)? {
        return Ok(Some(Some(reason)));
    }
    let current = crate::lua_api::globals::unit_misc::existing_guid_for_unit(sim, "player")
        .ok_or_else(|| rilua::runtime_error("currency current character GUID not modeled"))?;
    let valid_source = has_valid_currency_transfer_source(list, id, &current);
    Ok((!valid_source).then_some(Some(6)))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn has_valid_currency_transfer_source(
    list: &crate::c_api::currency_list::CurrencyListState,
    id: i32,
    current: &str,
) -> bool {
    list.account_currency_sources
        .get(&id)
        .is_some_and(|sources| {
            sources
                .iter()
                .any(|source| source.character_guid != current && source.quantity > 0)
        })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_transfer_context_rejection(
    sim: &crate::lua_api::state::SimState,
) -> Option<Option<i32>> {
    let list = &sim.currency_list;
    if !list.server_enabled {
        return Some(Some(10));
    }
    if sim.currency_transfer_in_progress {
        return Some(Some(9));
    }
    (!list.account_context_present).then_some(None)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_transfer_rules_rejection(
    rules: &crate::c_api::currency_list::CurrencyTransferRules,
    flags: u32,
) -> LuaResult<Option<i32>> {
    if currency_transfer_faction_rejection(rules, flags)? {
        return Ok(Some(5));
    }
    if !rules
        .award_condition_met
        .ok_or_else(|| rilua::runtime_error("currency award condition not modeled"))?
    {
        return Ok(Some(8));
    }
    if currency_transfer_cap_reached(rules)? {
        return Ok(Some(4));
    }
    Ok(None)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_transfer_faction_rejection(
    rules: &crate::c_api::currency_list::CurrencyTransferRules,
    flags: u32,
) -> LuaResult<bool> {
    if flags & (1 << 29) != 0
        && !rules
            .faction_key_0
            .ok_or_else(|| rilua::runtime_error("currency faction key 0 not modeled"))?
    {
        return Ok(true);
    }
    if flags & (1 << 28) != 0
        && !rules
            .faction_key_1
            .ok_or_else(|| rilua::runtime_error("currency faction key 1 not modeled"))?
    {
        return Ok(true);
    }
    Ok(false)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_transfer_cap_reached(
    rules: &crate::c_api::currency_list::CurrencyTransferRules,
) -> LuaResult<bool> {
    Ok(rules
        .quantity_cap_reached
        .ok_or_else(|| rilua::runtime_error("currency quantity cap not modeled"))?
        || rules
            .weekly_cap_reached
            .ok_or_else(|| rilua::runtime_error("currency weekly cap not modeled"))?)
}

// Retail CurrencyInfoDocumentation.lua:27-33,225-231,555-563.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_filter_requires_account_data(state: &mut LuaState) -> LuaResult<u32> {
    let required = borrow_state(state)?.currency_list.filter() == 2;
    state.push(Val::Bool(required));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_currency_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = borrow_state(state)?.currency_list.filter();
    state.push(Val::Num(f64::from(filter)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn account_currency_data_ready(state: &mut LuaState) -> LuaResult<u32> {
    let ready = borrow_state(state)?.currency_list.account_data_ready();
    state.push(Val::Bool(ready));
    Ok(1)
}

// Retail CurrencyInfoDocumentation.lua:516-518.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn request_account_currency_data(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .currency_list
        .request_account_data();
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn fetch_currency_data_from_account_characters(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let Some(sources) = read_account_character_currency_sources(state, currency_id)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Val::Table(data) = create_table_with_capacity(state, sources.len()) else {
        return Err(rilua::runtime_error(
            "FetchCurrencyDataFromAccountCharacters: table allocation failed",
        ));
    };
    for (index, source) in sources.iter().enumerate() {
        push_account_character_currency_source(
            state,
            data,
            (index + 1) as f64,
            currency_id,
            source,
        );
    }
    state.push(Val::Table(data));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_account_character_currency_sources(
    state: &LuaState,
    currency_id: i32,
) -> LuaResult<Option<Vec<crate::c_api::currency_list::CurrencyAccountSource>>> {
    let sim = borrow_state(state)?;
    if !sim.currency_list.account_data_ready() {
        return Ok(None);
    }
    Ok(Some(
        sim.currency_list
            .account_currency_sources
            .get(&currency_id)
            .cloned()
            .unwrap_or_default(),
    ))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn push_account_character_currency_source(
    state: &mut LuaState,
    data: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    index: f64,
    currency_id: i32,
    source: &crate::c_api::currency_list::CurrencyAccountSource,
) {
    let row = create_table_with_capacity(state, 5);
    let character_guid = create_string(state, &source.character_guid);
    let character_name = create_string(state, &source.character_name);
    let full_character_name = create_string(state, &source.full_character_name);
    table_set_static(state, row, "characterGUID", character_guid);
    table_set_static(state, row, "characterName", character_name);
    table_set_static(state, row, "fullCharacterName", full_character_name);
    table_set_static(state, row, "currencyID", Val::Num(f64::from(currency_id)));
    table_set_static(state, row, "quantity", Val::Num(source.quantity as f64));
    table_set_num(state, data, index, row);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const MAX_TRANSFERABLE_AMOUNT_USAGE: &str = "Usage: local maxTransferableAmount = C_CurrencyInfo.GetMaxTransferableAmountFromQuantity(currencyID, requestedQuantity)";
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const COST_TO_TRANSFER_CURRENCY_USAGE: &str = "Usage: local totalQuantityConsumed = C_CurrencyInfo.GetCostToTransferCurrency(currencyID, quantity)";

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn transfer_percentage(currency_id: i32) -> Option<f32> {
    let (_, _, percentage) = sim_data::currency_transfer::get(currency_id)?;
    let percentage = percentage as f32;
    (percentage > 0.0).then_some(percentage)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_max_transferable_amount_from_quantity(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = crate::c_api::helpers::read_untainted_signed32_argument(
        state,
        1,
        "C_CurrencyInfo.GetMaxTransferableAmountFromQuantity",
        MAX_TRANSFERABLE_AMOUNT_USAGE,
    )?;
    let quantity = u32::from_stack(state, 2)?;
    // INFERRED (R88es): multiply the kept share by the quantity in f32, then truncate.
    let amount = transfer_percentage(currency_id)
        .map(|percentage| (percentage * 0.01_f32 * quantity as f32) as u32);
    state.push(amount.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_cost_to_transfer_currency(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = crate::c_api::helpers::read_untainted_signed32_argument(
        state,
        1,
        "C_CurrencyInfo.GetCostToTransferCurrency",
        COST_TO_TRANSFER_CURRENCY_USAGE,
    )?;
    let quantity = u32::from_stack(state, 2)?;
    let cost = currency_transfer_cost(currency_id, quantity);
    state.push(cost.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn currency_transfer_cost(currency_id: i32, quantity: u32) -> Option<u32> {
    // INFERRED (R88es): gross quantity is ceil((100 / kept share) * requested amount) in f32.
    transfer_percentage(currency_id)
        .map(|percentage| ((100.0_f32 / percentage) * quantity as f32).ceil() as u32)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_currency_filter(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Nil => return Err(rilua::runtime_error("currency filter is required")),
        Val::Num(number) => number,
        Val::Str(_) => val_to_string(state, value)
            .and_then(|text| text.trim().parse::<f64>().ok())
            .unwrap_or(0.0),
        _ => 0.0,
    };
    if !number.is_finite() || number < i32::MIN as f64 || number > i32::MAX as f64 {
        return Err(rilua::runtime_error("currency filter is out of range"));
    }
    let filter = number.trunc() as i32;
    if !(0..=2).contains(&filter) {
        return Err(rilua::runtime_error("currency filter is out of range"));
    }
    borrow_state_mut(state)?.currency_list.set_filter(filter);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "CURRENCY_DISPLAY_UPDATE",
        &[],
    )?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn expand_currency_list(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let expanded = bool::from_stack(state, 2)?;
    #[cfg(feature = "client-wowforever")]
    let selection = read_token_frame_selection(state)?;
    borrow_state_mut(state)?
        .currency_list
        .set_header_expanded(index, expanded);
    #[cfg(feature = "client-wowforever")]
    if let Some((frame, row_key)) = selection {
        sync_token_frame_selection(state, frame, row_key)?;
    }
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn read_token_frame_selection(state: &mut LuaState) -> LuaResult<Option<(Val, i32)>> {
    use crate::lua_api::methods::table_get_static;
    let frame = table_get_static(state, Val::Table(state.global), "TokenFrame");
    let Val::Num(index) = table_get_static(state, frame, "selectedID") else {
        return Ok(None);
    };
    Ok(borrow_state(state)?
        .currency_list
        .displayed_entry(index as i32)
        .filter(|(_, entry)| !entry.is_header)
        .map(|(key, _)| (frame, key)))
}

// INFERRED (R88h248): rebase the Camelot panel's selection before its caller refreshes.
#[cfg(feature = "client-wowforever")]
fn sync_token_frame_selection(state: &mut LuaState, frame: Val, row_key: i32) -> LuaResult<()> {
    let offset = borrow_state(state)?
        .currency_list
        .displayed_entries()
        .iter()
        .position(|(key, _)| *key == row_key);
    let index = offset.map_or(Val::Nil, |offset| Val::Num((offset + 1) as f64));
    table_set_static(state, frame, "selectedID", index);
    if offset.is_none() {
        table_set_static(state, frame, "selectedToken", Val::Nil);
    }
    Ok(())
}

fn c_currency_get_list_size(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let size = borrow_state(state)?.currency_list.displayed_entries().len() as f64;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let size = currency_data::currency_list_size() as f64;
    state.push(Val::Num(size));
    Ok(1)
}

pub(crate) fn read_currency_list_entry(
    state: &LuaState,
    index: i32,
) -> LuaResult<Option<currency_data::CurrencyEntry>> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        Ok(borrow_state(state)?
            .currency_list
            .displayed_entry(index)
            .map(|(_, entry)| entry))
    }
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        let _ = state;
        Ok(currency_data::get_currency_list_entry(index).copied())
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_currency_unused(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let unused = bool::from_stack(state, 2)?;
    let Some(entry) = read_currency_list_entry(state, index)? else {
        return Ok(0);
    };
    if entry.is_header {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(info) = sim.currency_info.get_mut(&entry.currency_id) {
        info.is_type_unused = unused;
        #[cfg(feature = "client-wowforever")]
        sim.currency_list.set_unused(entry.currency_id, unused);
    }
    Ok(0)
}

fn c_currency_get_list_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(entry) = read_currency_list_entry(state, index)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(display) = read_currency_list_display_info(state, &entry)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table_with_capacity(state, CURRENCY_LIST_INFO_HASH_FIELDS);
    table_set_static(
        state,
        info,
        "currencyTypesID",
        Val::Num(entry.currency_id as f64),
    );
    write_currency_row_display_fields(state, info, &display);
    write_currency_list_status_fields(state, info, &entry);
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    write_modern_currency_list_fields(state, info, index, &entry, &display)?;
    #[cfg(feature = "client-mists")]
    write_mists_currency_list_watch(state, info, &entry)?;
    write_currency_list_limits(state, info, &display);
    state.push(info);
    Ok(1)
}

fn write_currency_list_limits(state: &mut LuaState, info: Val, display: &CurrencyInfo) {
    table_set_static(
        state,
        info,
        "maxQuantity",
        Val::Num(display.max_quantity as f64),
    );
    table_set_static(state, info, "quality", Val::Num(display.quality as f64));
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn write_modern_currency_list_fields(
    state: &mut LuaState,
    info: Val,
    index: i32,
    entry: &currency_data::CurrencyEntry,
    display: &CurrencyInfo,
) -> LuaResult<()> {
    write_modern_currency_list_identity(state, info, entry);
    let watched = borrow_state(state)?.currency_list.is_watched(entry);
    table_set_static(state, info, "isShowInBackpack", Val::Bool(watched));
    table_set_static(
        state,
        info,
        "isTypeUnused",
        Val::Bool(display.is_type_unused),
    );
    #[cfg(feature = "retail-12-1-5")]
    {
        table_set_static(state, info, "discovered", Val::Bool(display.discovered));
        write_currency_transfer_fields(state, info, display);
    }
    #[cfg(feature = "client-wowforever")]
    write_forever_currency_list_fields(state, info, entry, display);
    if entry.is_header {
        let expanded = borrow_state(state)?.currency_list.header_expanded(index);
        table_set_static(state, info, "isHeaderExpanded", Val::Bool(expanded));
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn write_modern_currency_list_identity(
    state: &mut LuaState,
    info: Val,
    entry: &currency_data::CurrencyEntry,
) {
    table_set_static(
        state,
        info,
        "currencyID",
        Val::Num(entry.currency_id as f64),
    );
    table_set_static(
        state,
        info,
        "currencyListDepth",
        Val::Num(entry.depth as f64),
    );
}

#[cfg(feature = "client-wowforever")]
fn write_forever_currency_list_fields(
    state: &mut LuaState,
    info: Val,
    entry: &currency_data::CurrencyEntry,
    display: &CurrencyInfo,
) {
    table_set_static(state, info, "discovered", Val::Bool(entry.is_discovered));
    write_currency_weekly_fields(state, info, display);
    write_currency_transfer_fields(state, info, display);
    let transferable = transfer_percentage(entry.currency_id).is_some();
    table_set_static(
        state,
        info,
        "isAccountTransferable",
        Val::Bool(transferable),
    );
}

#[cfg(feature = "client-mists")]
fn write_mists_currency_list_watch(
    state: &mut LuaState,
    info: Val,
    entry: &currency_data::CurrencyEntry,
) -> LuaResult<()> {
    let watched = {
        let sim = borrow_state(state)?;
        mists_currency_is_watched(&sim, entry)
    };
    table_set_static(state, info, "isShowInBackpack", Val::Bool(watched));
    Ok(())
}

fn read_currency_list_display_info(
    state: &LuaState,
    entry: &currency_data::CurrencyEntry,
) -> LuaResult<Option<CurrencyInfo>> {
    if entry.is_header {
        return Ok(Some(CurrencyInfo {
            name: entry.name.to_string(),
            quantity: entry.quantity,
            max_quantity: entry.max_quantity,
            icon_file_id: entry.icon_file_id,
            quality: entry.quality,
            ..CurrencyInfo::default()
        }));
    }
    Ok(borrow_state(state)?
        .currency_info
        .get(&entry.currency_id)
        .cloned())
}

/// The currency hyperlink of a displayed list row, or one nil when the index is
/// outside the displayed count.
///
/// The client getter range-checks the displayed count and publishes one nil for
/// a null link; it does not call the link builder in that case. It has no header
/// test, so a header row reaches the shared builder with its own ID and passes a
/// constant amount of zero.
fn c_currency_get_list_link(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(entry) = read_currency_list_entry(state, index)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let link = build_currency_link(state, entry.currency_id, 0)?;
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

/// `C_CurrencyInfo.GetCurrencyLink(type[, amount])`, published where the pinned
/// APIDocumentation declares it (Retail, PTR, Forever). The optional amount is
/// forwarded to the shared builder, zero when absent.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn c_currency_get_currency_link(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let amount = Option::<i32>::from_stack(state, 2)?.unwrap_or(0);
    let link = build_currency_link(state, currency_id, amount)?;
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

/// The one native currency-link builder (decomp Round 2 Q1, builds 70688 / 70668 /
/// 70707). Both link getters call it with a currency id and an amount and get
/// `|cnIQ<n>:|Hcurrency:<id>:<amount>|h[<name>]|h|r`, where `<n>` is the resolved
/// record's quality and `[<name>]` its plain name.
///
/// The builder formats into one destination buffer that is zero-initialised once
/// and never cleared, and it formats only when the id resolves. An unresolved id
/// (zero, or absent from currency data) therefore republishes the buffer itself:
/// empty until the first link is built, then the last built link.
pub(crate) fn build_currency_link(
    state: &mut LuaState,
    currency_id: i32,
    amount: i32,
) -> LuaResult<String> {
    let record = borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .cloned();
    let Some(record) = record else {
        return Ok(borrow_state(state)?.currency_link_buffer.clone());
    };
    let link = format!(
        "|cnIQ{}:|Hcurrency:{currency_id}:{amount}|h[{}]|h|r",
        record.quality, record.name
    );
    borrow_state_mut(state)?.currency_link_buffer = link.clone();
    Ok(link)
}

fn write_currency_row_display_fields(state: &mut LuaState, table: Val, display: &CurrencyInfo) {
    let name = create_string(state, &display.name);
    table_set_static(state, table, "name", name);
    table_set_static(state, table, "quantity", Val::Num(display.quantity as f64));
    table_set_static(
        state,
        table,
        "iconFileID",
        Val::Num(display.icon_file_id as f64),
    );
}

fn write_currency_list_status_fields(
    state: &mut LuaState,
    info: Val,
    entry: &currency_data::CurrencyEntry,
) {
    table_set_static(state, info, "isHeader", Val::Bool(entry.is_header));
    table_set_static(
        state,
        info,
        "isHeaderExpanded",
        Val::Bool(entry.is_header_expanded),
    );
    table_set_static(
        state,
        info,
        "isShowInBackpack",
        Val::Bool(entry.is_show_in_backpack),
    );
}

fn c_currency_get_coin_texture_string(state: &mut LuaState) -> LuaResult<u32> {
    let amount = i64::from_stack(state, 1)?;
    let amount = create_string(state, &format!("{amount}"));
    state.push(amount);
    Ok(1)
}

fn c_currency_get_coin_icon(state: &mut LuaState) -> LuaResult<u32> {
    let amount = i64::from_stack(state, 1)?;
    let icon = coin_icon_for_amount(amount);
    state.push(Val::Num(icon as f64));
    Ok(1)
}

fn c_currency_get_coin_text(state: &mut LuaState) -> LuaResult<u32> {
    let amount = i64::from_stack(state, 1)?;
    let separator = Option::<String>::from_stack(state, 2)?.unwrap_or_else(|| ", ".to_string());
    let text = coin_text(amount, &separator);
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

fn coin_icon_for_amount(amount: i64) -> i32 {
    let abs_amount = amount.unsigned_abs();
    if abs_amount >= 10_000 {
        return GOLD_COIN_ICON_FILE_ID;
    }
    if abs_amount >= 100 {
        return SILVER_COIN_ICON_FILE_ID;
    }
    COPPER_COIN_ICON_FILE_ID
}

pub(crate) fn coin_text(amount: i64, separator: &str) -> String {
    let sign = if amount < 0 { "-" } else { "" };
    let abs_amount = amount.unsigned_abs();
    let gold = abs_amount / 10_000;
    let silver = (abs_amount / 100) % 100;
    let copper = abs_amount % 100;

    let mut parts = Vec::new();
    if gold > 0 {
        parts.push(format!("{sign}{gold} Gold"));
    }
    if silver > 0 {
        parts.push(format!("{silver} Silver"));
    }
    if copper > 0 || parts.is_empty() {
        parts.push(format!("{copper} Copper"));
    }
    parts.join(separator)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_currency_backpack(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let watched = bool::from_stack(state, 2)?;
    if let Some(entry) = read_currency_list_entry(state, index)? {
        update_currency_watch(state, entry.currency_id, watched)?;
    }
    Ok(0)
}

#[cfg(feature = "client-mists")]
pub(crate) fn register_mists_legacy_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetCurrencyListInfo",
        get_mists_currency_list_info,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetBackpackCurrencyInfo",
        get_mists_backpack_currency_info,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "SetCurrencyBackpack",
        set_mists_currency_backpack,
    )
}

#[cfg(feature = "client-mists")]
fn read_mists_numeric_argument(state: &LuaState, index: i32, api: &str) -> LuaResult<f64> {
    let value = stack_val(state, index);
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.trim().parse().ok()),
        _ => None,
    }
    .filter(|number: &f64| number.is_finite())
    .ok_or_else(|| rilua::runtime_error(format!("{api} expects a numeric argument")))?;
    Ok(number)
}

#[cfg(feature = "client-mists")]
fn read_mists_currency_index(state: &LuaState, api: &str) -> LuaResult<i32> {
    let number = read_mists_numeric_argument(state, 1, api)?;
    if number < i32::MIN as f64 || number > i32::MAX as f64 {
        return Err(rilua::runtime_error(format!("{api} index is out of range")));
    }
    Ok(number as i32)
}

#[cfg(feature = "client-mists")]
fn set_mists_currency_backpack(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_mists_currency_index(state, "SetCurrencyBackpack")?;
    let enabled = read_mists_numeric_argument(state, 2, "SetCurrencyBackpack")? != 0.0;
    if let Some(entry) = read_currency_list_entry(state, index)? {
        if !entry.is_header {
            update_currency_watch(state, entry.currency_id, enabled)?;
        }
    }
    Ok(0)
}

/// `name, isHeader, isExpanded, isUnused, isWatched`; a currency adds `count, icon,
/// maximum, hasWeeklyMaximum, earnedThisWeek, isTradeable, currencyID`. An index outside
/// the list gives no values. VERIFIED on Mists 5.5.4 (clean room request 104).
#[cfg(feature = "client-mists")]
fn get_mists_currency_list_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_mists_currency_index(state, "GetCurrencyListInfo")?;
    let Some(entry) = read_currency_list_entry(state, index)? else {
        return Ok(0);
    };
    let Some(display) = read_currency_list_display_info(state, &entry)? else {
        return Ok(0);
    };
    let watched = mists_currency_is_watched(&borrow_state(state)?, &entry);
    let name = create_string(state, &display.name);
    let mut row = vec![
        name,
        Val::Bool(entry.is_header),
        Val::Bool(entry.is_header_expanded),
        Val::Bool(display.is_type_unused),
        Val::Bool(watched),
    ];
    if !entry.is_header {
        row.extend([
            mists_currency_count(&display),
            mists_currency_icon(&display),
            Val::Num(f64::from(display.max_quantity)),
            Val::Bool(display.max_weekly_quantity > 0),
            Val::Num(f64::from(display.quantity_earned_this_week)),
            Val::Bool(display.is_tradeable),
            Val::Num(f64::from(entry.currency_id)),
        ]);
    }
    let count = row.len() as u32;
    for value in row {
        state.push(value);
    }
    Ok(count)
}

/// VERIFIED on Mists 5.5.4 (clean room request 104): the legacy getters divide the
/// count of a scaled currency by 100, not the maximum. INFERRED: integer division.
#[cfg(feature = "client-mists")]
fn mists_currency_count(display: &CurrencyInfo) -> Val {
    let divisor = if currency_data::mists::scales_count(display.currency_id) {
        100
    } else {
        1
    };
    Val::Num(f64::from(display.quantity / divisor))
}

#[cfg(feature = "client-mists")]
fn mists_currency_icon(display: &CurrencyInfo) -> Val {
    match display.icon_file_id {
        0 => Val::Nil,
        icon => Val::Num(f64::from(icon)),
    }
}

#[cfg(feature = "client-mists")]
fn get_mists_backpack_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_mists_currency_index(state, "GetBackpackCurrencyInfo")?;
    let Some(entry) = read_backpack_currency_entry(state, index)? else {
        return Ok(push_empty_backpack_currency_info(state));
    };
    let display = borrow_state(state)?
        .currency_info
        .get(&entry.currency_id)
        .cloned();
    let Some(display) = display else {
        return Ok(push_empty_backpack_currency_info(state));
    };
    let name = create_string(state, &display.name);
    state.push(name);
    state.push(mists_currency_count(&display));
    state.push(mists_currency_icon(&display));
    state.push(Val::Num(f64::from(entry.currency_id)));
    Ok(4)
}

#[cfg(feature = "client-mists")]
fn push_empty_backpack_currency_info(state: &mut LuaState) -> u32 {
    for _ in 0..4 {
        state.push(Val::Nil);
    }
    4
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_currency_backpack_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let watched = bool::from_stack(state, 2)?;
    update_currency_watch(state, currency_id, watched)?;
    Ok(0)
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
fn update_currency_watch(state: &LuaState, currency_id: i32, watched: bool) -> LuaResult<()> {
    if currency_data::get_currency_by_id(currency_id).is_none() {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    let Some(info) = sim.currency_info.get_mut(&currency_id) else {
        return Ok(());
    };
    info.is_show_in_backpack = watched;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    sim.currency_list.set_watched(currency_id, watched);
    #[cfg(feature = "client-mists")]
    sim.mists_currency_watch_overrides
        .insert(currency_id, watched);
    Ok(())
}

#[cfg(feature = "client-mists")]
fn mists_currency_is_watched(
    sim: &crate::lua_api::state::SimState,
    entry: &currency_data::CurrencyEntry,
) -> bool {
    sim.mists_currency_watch_overrides
        .get(&entry.currency_id)
        .copied()
        .unwrap_or(entry.is_show_in_backpack)
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) fn read_backpack_currency_entry(
    state: &LuaState,
    index: i32,
) -> LuaResult<Option<&'static currency_data::CurrencyEntry>> {
    let Ok(offset) = usize::try_from(index.saturating_sub(1)) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let entries = (1..=currency_data::currency_list_size())
        .filter_map(currency_data::get_currency_list_entry)
        .filter(|entry| !entry.is_header);
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let entry = entries
        .filter(|entry| sim.currency_list.is_watched(entry))
        .nth(offset);
    #[cfg(feature = "client-mists")]
    let entry = entries
        .filter(|entry| mists_currency_is_watched(&sim, entry))
        .nth(offset);
    Ok(entry)
}

#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
)))]
pub(crate) fn read_backpack_currency_entry(
    _state: &LuaState,
    index: i32,
) -> LuaResult<Option<&'static currency_data::CurrencyEntry>> {
    Ok(currency_data::backpack_currencies().nth(index.saturating_sub(1) as usize))
}

fn c_currency_get_backpack_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(entry) = read_backpack_currency_entry(state, index)? else {
        return Ok(0);
    };
    let display = borrow_state(state)?
        .currency_info
        .get(&entry.currency_id)
        .cloned();
    let Some(display) = display else {
        return Ok(0);
    };
    let info = create_table(state);
    table_set(
        state,
        info,
        "currencyTypesID",
        Val::Num(entry.currency_id as f64),
    );
    write_currency_row_display_fields(state, info, &display);
    state.push(info);
    Ok(1)
}

fn push_currency_info_table(state: &mut LuaState, info: &CurrencyInfo) -> Val {
    let t = create_table_with_capacity(state, CURRENCY_INFO_HASH_FIELDS);
    write_currency_identity_fields(state, t, info);
    write_currency_quantity_fields(state, t, info);
    write_currency_flag_fields(state, t, info);
    write_currency_weekly_fields(state, t, info);
    write_currency_transfer_fields(state, t, info);
    t
}

fn write_currency_identity_fields(state: &mut LuaState, t: Val, info: &CurrencyInfo) {
    let name = create_string(state, &info.name);
    let description = create_string(state, &info.description);
    table_set_static(state, t, "currencyID", Val::Num(info.currency_id as f64));
    table_set_static(state, t, "name", name);
    table_set_static(state, t, "description", description);
    table_set_static(state, t, "iconFileID", Val::Num(info.icon_file_id as f64));
    table_set_static(state, t, "quality", Val::Num(info.quality as f64));
    table_set_static(
        state,
        t,
        "currencyListDepth",
        Val::Num(info.currency_list_depth as f64),
    );
}

fn write_currency_quantity_fields(state: &mut LuaState, t: Val, info: &CurrencyInfo) {
    table_set_static(state, t, "quantity", Val::Num(info.quantity as f64));
    table_set_static(state, t, "maxQuantity", Val::Num(info.max_quantity as f64));
    table_set_static(state, t, "totalEarned", Val::Num(info.total_earned as f64));
    table_set_static(
        state,
        t,
        "trackedQuantity",
        Val::Num(info.tracked_quantity as f64),
    );
    table_set_static(
        state,
        t,
        "useTotalEarnedForMaxQty",
        Val::Bool(info.use_total_earned_for_max_qty),
    );
}

fn write_currency_flag_fields(state: &mut LuaState, t: Val, info: &CurrencyInfo) {
    table_set_static(state, t, "isHeader", Val::Bool(info.is_header));
    table_set_static(
        state,
        t,
        "isHeaderExpanded",
        Val::Bool(info.is_header_expanded),
    );
    table_set_static(
        state,
        t,
        "isShowInBackpack",
        Val::Bool(info.is_show_in_backpack),
    );
    table_set_static(state, t, "discovered", Val::Bool(info.discovered));
    table_set_static(state, t, "isTradeable", Val::Bool(info.is_tradeable));
    table_set_static(state, t, "isTypeUnused", Val::Bool(info.is_type_unused));
}

fn write_currency_weekly_fields(state: &mut LuaState, t: Val, info: &CurrencyInfo) {
    table_set_static(
        state,
        t,
        "canEarnPerWeek",
        Val::Bool(info.can_earn_per_week),
    );
    table_set_static(
        state,
        t,
        "maxWeeklyQuantity",
        Val::Num(info.max_weekly_quantity as f64),
    );
    table_set_static(
        state,
        t,
        "quantityEarnedThisWeek",
        Val::Num(info.quantity_earned_this_week as f64),
    );
    table_set_static(
        state,
        t,
        "rechargingAmountPerCycle",
        Val::Num(info.recharging_amount_per_cycle as f64),
    );
    table_set_static(
        state,
        t,
        "rechargingCycleDurationMS",
        Val::Num(info.recharging_cycle_duration_ms as f64),
    );
}

fn write_currency_transfer_fields(state: &mut LuaState, t: Val, info: &CurrencyInfo) {
    table_set_static(
        state,
        t,
        "isAccountTransferable",
        Val::Bool(info.is_account_transferable),
    );
    table_set_static(state, t, "isAccountWide", Val::Bool(info.is_account_wide));
    match info.transfer_percentage {
        Some(pct) => table_set_static(state, t, "transferPercentage", Val::Num(pct)),
        None => table_set_static(state, t, "transferPercentage", Val::Nil),
    }
}

fn push_currency_info_by_id(state: &mut LuaState, currency_id: i32) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .cloned();
    let Some(info) = info else {
        return Ok(0);
    };
    let table = push_currency_info_table(state, &info);
    state.push(table);
    Ok(1)
}

// Retail and Forever 70707 CurrencyInfoDocumentation.lua:210–222.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_currency_description(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let description = borrow_state(state)?
        .currency_info
        .get(&id)
        .map(|info| info.description.clone())
        .unwrap_or_default();
    // INFERRED: the declared non-nil string is empty for an unknown currency.
    let text = create_string(state, &description);
    state.push(text);
    Ok(1)
}

fn c_currency_get_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    push_currency_info_by_id(state, currency_id)
}

fn c_currency_get_basic_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let quantity = match stack_val(state, 2) {
        Val::Num(n) => n as i32,
        _ => 0,
    };
    push_currency_display_info_by_id(state, currency_id, quantity)
}

fn c_currency_get_currency_info_from_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(link) = val_to_string(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let Some(currency_id) = parse_currency_id_from_link(&link) else {
        return Ok(0);
    };
    push_currency_info_by_id(state, currency_id)
}

fn c_currency_get_azerite_currency_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1553.0));
    Ok(1)
}

fn c_currency_get_war_resources_currency_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1560.0));
    Ok(1)
}

/// VERIFIED (WM50, Retail): native writes this literal constant and publishes one number.
/// INFERRED Forever publication: CurrencyInfoDocumentation.lua:337; shared catalog row 2003.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn c_currency_get_dragon_isles_supplies_currency_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(2003.0));
    Ok(1)
}

fn c_currency_get_currency_container_info(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let quantity = i32::from_stack(state, 2)?;
    push_currency_display_info_by_id(state, currency_id, quantity)
}

fn push_currency_display_info_by_id(
    state: &mut LuaState,
    currency_id: i32,
    quantity: i32,
) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .cloned();
    let Some(info) = info else {
        return Ok(0);
    };
    let t = create_table_with_capacity(state, CURRENCY_DISPLAY_INFO_HASH_FIELDS);
    let name = create_string(state, &info.name);
    let description = create_string(state, &info.description);
    table_set_static(state, t, "actualAmount", Val::Num(quantity as f64));
    table_set_static(state, t, "displayAmount", Val::Num(quantity as f64));
    table_set_static(state, t, "name", name);
    table_set_static(state, t, "description", description);
    table_set_static(state, t, "icon", Val::Num(info.icon_file_id as f64));
    table_set_static(state, t, "quality", Val::Num(info.quality as f64));
    state.push(t);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_currency_id_from_link(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let link = val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("currencyLink must be a string"))?;
    // INFERRED: the original reagent consumer distinguishes non-currency links by a nonpositive result.
    let id = parse_currency_id_from_link(&link)
        .filter(|id| *id > 0)
        .unwrap_or_default();
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

/// Parse the currency id from a `|Hcurrency:<id>:...|h` link.
/// Returns `None` for non-currency links or malformed input.
fn parse_currency_id_from_link(link: &str) -> Option<i32> {
    let after_prefix = link.split("|Hcurrency:").nth(1)?;
    let id_str = after_prefix.split(':').next()?;
    id_str.parse::<i32>().ok()
}

pub(super) fn register_c_bank(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Bank")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "FetchDepositedMoney",
        c_bank_fetch_deposited_money,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "FetchNumPurchasedBankTabs",
        c_bank_fetch_num_purchased_bank_tabs,
    )?;
    Ok(())
}

fn c_bank_fetch_deposited_money(state: &mut LuaState) -> LuaResult<u32> {
    let kind = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let value = borrow_state(state)?
        .forever_startup
        .bank_access
        .get(&kind)
        .map_or(0, |access| access.money);
    state.push(Val::Num(value as f64));
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn get_currency_info_returns_seeded_full_row() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (name, field_count): (String, i32) = env
            .eval(
                r#"
                local info = C_CurrencyInfo.GetCurrencyInfo(515)
                local count = 0
                for _ in pairs(info) do
                    count = count + 1
                end
                return info.name, count
                "#,
            )
            .expect("currency info should evaluate");

        assert_eq!(name, "Darkmoon Prize Ticket");
        assert_eq!(field_count, CURRENCY_INFO_HASH_FIELDS as i32);
    }

    // Native link builder (decomp Round 2 Q1.b, builds 70688 / 70668 / 70707):
    // `|cnIQ<n>:|Hcurrency:<id>:<amount>|h[<name>]|h|r`, named quality token,
    // payload amount always present, list getter passes a constant zero.
    // Wrath pins no generated documentation; the reader is unpublished there.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn currency_list_link_uses_the_native_quality_token_format() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (link, expected): (String, String) = env
            .eval(
                r#"
                local link, expected
                for index = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local info = C_CurrencyInfo.GetCurrencyListInfo(index)
                    if not info.isHeader and not link then
                        link = C_CurrencyInfo.GetCurrencyListLink(index)
                        expected = "|cnIQ" .. info.quality .. ":|Hcurrency:"
                            .. info.currencyTypesID .. ":0|h[" .. info.name .. "]|h|r"
                    end
                end
                return link, expected
                "#,
            )
            .expect("currency list link should evaluate");

        assert_eq!(link, expected);
    }

    // Native shared destination buffer (decomp Round 2 Q1.c): the builder is
    // zero-initialised once and never cleared, so an id that does not resolve
    // publishes the buffer itself. A header row carries id zero.
    // Wrath pins no generated documentation; the reader is unpublished there.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn currency_list_link_header_row_publishes_the_untouched_buffer() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (kind, link): (String, String) = env
            .eval(
                r#"
                local index
                for candidate = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    if C_CurrencyInfo.GetCurrencyListInfo(candidate).isHeader then
                        index = candidate
                        break
                    end
                end
                assert(index, "the displayed list holds a header row")
                local link = C_CurrencyInfo.GetCurrencyListLink(index)
                return type(link), link
                "#,
            )
            .expect("header row link should evaluate");

        assert_eq!(kind, "string", "the builder always publishes a cstring");
        assert_eq!(link, "", "the shared buffer starts empty, and is not nil");
    }

    // Wrath pins no generated documentation; the reader is unpublished there.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn currency_list_link_header_row_repeats_the_previous_link() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (header_link, previous): (String, String) = env
            .eval(
                r#"
                local headerIndex, rowIndex
                for candidate = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local row = C_CurrencyInfo.GetCurrencyListInfo(candidate)
                    if row.isHeader then
                        headerIndex = headerIndex or candidate
                    elseif not rowIndex then
                        rowIndex = candidate
                    end
                end
                assert(headerIndex and rowIndex, "the list holds a header and a currency row")
                local previous = C_CurrencyInfo.GetCurrencyListLink(rowIndex)
                return C_CurrencyInfo.GetCurrencyListLink(headerIndex), previous
                "#,
            )
            .expect("header row link should evaluate");

        assert!(!previous.is_empty(), "a currency row builds a link");
        assert_eq!(header_link, previous, "the buffer keeps the last link");
    }

    // Native `GetCurrencyLink` forwards the optional amount, zero when absent
    // (decomp Round 2 Q1.a), to the same builder as the list getter.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn currency_link_forwards_the_amount_to_the_shared_builder() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (plain, with_amount, head, name): (String, String, String, String) = env
            .eval(
                r#"
                local info
                for index = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local row = C_CurrencyInfo.GetCurrencyListInfo(index)
                    if not row.isHeader then
                        info = row
                        break
                    end
                end
                assert(info, "the displayed list holds a currency row")
                return C_CurrencyInfo.GetCurrencyLink(info.currencyTypesID),
                    C_CurrencyInfo.GetCurrencyLink(info.currencyTypesID, 1847),
                    "|cnIQ" .. info.quality .. ":|Hcurrency:" .. info.currencyTypesID .. ":",
                    info.name
                "#,
            )
            .expect("currency link should evaluate");

        assert_eq!(plain, format!("{head}0|h[{name}]|h|r"));
        assert_eq!(with_amount, format!("{head}1847|h[{name}]|h|r"));
    }

    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn currency_link_reuses_the_shared_buffer_for_an_unknown_id() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (known, stale_kind, stale): (String, String, String) = env
            .eval(
                r#"
                local info
                for index = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local row = C_CurrencyInfo.GetCurrencyListInfo(index)
                    if not row.isHeader then
                        info = row
                        break
                    end
                end
                local known = C_CurrencyInfo.GetCurrencyLink(info.currencyTypesID)
                local stale = C_CurrencyInfo.GetCurrencyLink(999999)
                return known, type(stale), stale
                "#,
            )
            .expect("currency link should evaluate");

        assert!(!known.is_empty(), "a known id builds a link");
        assert_eq!(stale_kind, "string", "the builder publishes a cstring");
        assert_eq!(stale, known, "an unresolved id leaves the buffer untouched");
    }

    // Wrath pins no generated documentation; the reader is unpublished there.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn currency_list_link_returns_one_nil_past_the_list() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (count, value_is_nil): (i32, bool) = env
            .eval(
                r#"
                local size = C_CurrencyInfo.GetCurrencyListSize()
                return select('#', C_CurrencyInfo.GetCurrencyListLink(size + 1)),
                    C_CurrencyInfo.GetCurrencyListLink(size + 1) == nil
                "#,
            )
            .expect("out-of-range link should evaluate");

        assert_eq!(count, 1, "the publisher emits nil for a null link");
        assert!(value_is_nil);
    }

    #[test]
    fn coin_text_formats_gold_silver_and_copper_parts() {
        assert_eq!(coin_text(0, ", "), "0 Copper");
        assert_eq!(coin_text(99, ", "), "99 Copper");
        assert_eq!(coin_text(12_345, " / "), "1 Gold / 23 Silver / 45 Copper");
        assert_eq!(coin_text(-10_000, ", "), "-1 Gold");
    }

    #[test]
    fn coin_icon_uses_highest_nonzero_denomination() {
        assert_eq!(coin_icon_for_amount(99), COPPER_COIN_ICON_FILE_ID);
        assert_eq!(coin_icon_for_amount(100), SILVER_COIN_ICON_FILE_ID);
        assert_eq!(coin_icon_for_amount(10_000), GOLD_COIN_ICON_FILE_ID);
        assert_eq!(coin_icon_for_amount(-10_000), GOLD_COIN_ICON_FILE_ID);
    }

    #[test]
    fn coin_icon_and_text_are_registered_on_c_currency_info() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (coin_icon, coin_text): (i32, String) = env
            .eval(
                "return C_CurrencyInfo.GetCoinIcon(12345), C_CurrencyInfo.GetCoinText(12345, ' / ')",
            )
            .expect("coin helpers should evaluate");

        assert_eq!(coin_icon, GOLD_COIN_ICON_FILE_ID);
        assert_eq!(coin_text, "1 Gold / 23 Silver / 45 Copper");
    }

    #[test]
    fn coin_helpers_can_be_aliased_by_deprecated_currency_script() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let aliases_match: bool = env
            .eval(
                r#"
                GetCoinIcon = C_CurrencyInfo.GetCoinIcon
                GetCoinText = C_CurrencyInfo.GetCoinText
                return GetCoinIcon == C_CurrencyInfo.GetCoinIcon
                    and GetCoinText == C_CurrencyInfo.GetCoinText
                "#,
            )
            .expect("coin aliases should evaluate");

        assert!(aliases_match);
    }
}

fn c_bank_fetch_num_purchased_bank_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let kind = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let count = borrow_state(state)?
        .forever_startup
        .purchased_bank_tabs
        .get(&kind)
        .map_or(0, Vec::len);
    state.push(Val::Num(count as f64));
    Ok(1)
}
