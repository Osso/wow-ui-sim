//! INFERRED: local catalog read projections over explicit host snapshots.
use super::*;
use crate::event::{Event, EventArg};
use crate::lua_api::methods::{borrow_state_mut, create_table_with_fields};
use crate::lua_bridge::TableBuilder;
use rilua::vm::{closure::RustFn, gc::arena::GcRef, table::Table};
use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogObservations {
    pub(super) balances: HashMap<String, String>,
    currency_offers: Vec<CurrencyOffer>,
    failure: Option<Failure>,
    availability_seconds: HashMap<i32, f64>,
    spell_visuals: HashMap<i32, SpellVisual>,
    refundable_decors: Vec<RefundableDecor>,
    show_housing_warning: bool,
}

impl CatalogObservations {
    pub(super) fn with_shipped_balance() -> Self {
        // Preserve the prior empty Hearthsteel balance in the shipped scenario;
        // the currency code is the pinned CatalogShopConstantsDocumentation value.
        Self {
            balances: HashMap::from([("XVV".into(), "0".into())]),
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CurrencyOffer {
    product_id: i32,
    currency_code: String,
    amount: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Failure {
    error_result_enum: Option<i32>,
    error_result_raw: Option<i32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SpellVisual {
    anim_id: Option<f64>,
    spell_visual_kit_id: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RefundableDecor {
    product_id: i32,
    decor_guid: String,
    time_remaining_seconds: f64,
    name: String,
    price: String,
}

const METHODS: &[(&str, RustFn)] = &[
    ("BulkRefundDecors", bulk_refund_decors),
    (
        "FindBestCurrencyProductForNeededAmount",
        best_currency_product,
    ),
    ("GetFailureInfo", failure_info),
    ("GetFirstCategoryByProductID", first_category),
    ("GetProductAvailabilityTimeRemainingSecs", availability),
    ("GetProductSortOrder", sort_order),
    ("GetRefundableDecors", refundable_decors),
    ("GetSpellVisualInfoForMount", mount_visual),
    ("GetVirtualCurrencyBalance", balance),
    ("IsProductIncludedInAnyBundle", included_in_bundle),
    ("OnLegalDisclaimerClicked", report_product),
    ("OnLegalPersonalizedOptOutClicked", report_opt_out),
    ("ProductDisplayedTelemetry", report_card),
    ("ProductSelectedTelemetry", report_card),
    ("PurchaseProduct", purchase_product),
    ("RefreshRefundableDecors", refresh_refundable_decors),
    #[cfg(not(feature = "client-ptr"))]
    ("RefreshVirtualCurrencyBalance", refresh_balance),
    ("ShouldShowHousingWarning", housing_warning),
    (
        "StartHousingVCPurchaseConfirmation",
        start_housing_currency_purchase,
    ),
];

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for &(name, function) in METHODS {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    if !cfg!(feature = "client-ptr") {
        table_set_rust_fn_static(
            state,
            ns,
            "ConfirmHousingPurchase",
            confirm_housing_purchase,
        )?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCatalogShopObservations", supply_observations)
}

fn supply_observations(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observations: CatalogObservations = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("invalid catalog observations: {err}")))?;
    borrow_state_mut(state)?.catalog_shop_products.observations = observations;
    Ok(0)
}

fn push_number(state: &mut LuaState, number: Option<f64>) -> LuaResult<u32> {
    state.push(number.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn best_currency_product(state: &mut LuaState) -> LuaResult<u32> {
    let code = String::from_stack(state, 1)?;
    let needed = f64::from_stack(state, 2)?;
    let product_id = borrow_state(state)?
        .catalog_shop_products
        .observations
        .currency_offers
        .iter()
        .filter(|row| row.currency_code == code && row.amount >= needed)
        .min_by(|lhs, rhs| lhs.amount.total_cmp(&rhs.amount))
        .map(|row| f64::from(row.product_id));
    push_number(state, product_id)
}

fn failure_info(state: &mut LuaState) -> LuaResult<u32> {
    let failure = borrow_state(state)?
        .catalog_shop_products
        .observations
        .failure
        .clone();
    let result = failure.as_ref().and_then(|row| row.error_result_enum);
    let raw = failure.as_ref().and_then(|row| row.error_result_raw);
    push_number(state, result.map(f64::from))?;
    push_number(state, raw.map(f64::from))?;
    Ok(2)
}

fn first_category(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    let category = {
        let sim = borrow_state(state)?;
        let catalog = &sim.catalog_shop_products;
        catalog
            .categories
            .iter()
            .find(|category| {
                category.available
                    && catalog.sections.iter().any(|(&(category_id, _), section)| {
                        category_id == category.id && section.product_ids.contains(&id)
                    })
            })
            .cloned()
    };
    match category {
        Some(row) => categories::push_category(state, &row),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn availability(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    let seconds = borrow_state(state)?
        .catalog_shop_products
        .observations
        .availability_seconds
        .get(&id)
        .copied();
    push_number(state, seconds)
}

fn sort_order(state: &mut LuaState) -> LuaResult<u32> {
    let category = read_public_id(state, 1)?;
    let section = read_public_id(state, 2)?;
    let product = read_public_id(state, 3)?;
    let order = borrow_state(state)?
        .catalog_shop_products
        .sections
        .get(&(category, section))
        .and_then(|row| row.product_ids.iter().position(|id| *id == product))
        .map(|index| (index + 1) as f64);
    push_number(state, order)
}

fn refundable_decors(state: &mut LuaState) -> LuaResult<u32> {
    let filter = match Val::from_stack(state, 1)? {
        Val::Nil => None,
        _ => Some(read_public_id(state, 1)?),
    };
    let rows: Vec<_> = borrow_state(state)?
        .catalog_shop_products
        .observations
        .refundable_decors
        .iter()
        .filter(|row| filter.is_none_or(|id| id == row.product_id))
        .cloned()
        .collect();
    let min_seconds = rows
        .iter()
        .map(|row| row.time_remaining_seconds)
        .min_by(f64::total_cmp)
        .unwrap_or(0.0);
    push_sequence(state, &rows, push_refundable_decor);
    state.push(Val::Num(min_seconds));
    Ok(2)
}

/// VERIFIED (clean-room 508-B): an empty list gives `BULK_REFUND_RESULT_RECEIVED` with
/// `InvalidRequest` in the call. INFERRED for the reply of the shop: it refunds the rows of the
/// host in full, and refuses a list with a decor that is not refundable.
fn bulk_refund_decors(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::crafting_input::read_array;
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    use crate::lua_api::methods::val_to_string;
    const EVENT: &str = "BULK_REFUND_RESULT_RECEIVED";
    const RESULT_OK: f64 = 0.0;
    const RESULT_INVALID_REQUEST: f64 = 2.0;
    let guids: Vec<String> = read_array(state, Val::from_stack(state, 1)?)?
        .into_iter()
        .filter_map(|guid| val_to_string(state, guid))
        .collect();
    if guids.is_empty() {
        dispatch_event_now(state, EVENT, &[Val::Num(RESULT_INVALID_REQUEST)])?;
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let rows = &mut sim.catalog_shop_products.observations.refundable_decors;
    let refundable = guids
        .iter()
        .all(|guid| rows.iter().any(|row| &row.decor_guid == guid));
    let result = if refundable {
        rows.retain(|row| !guids.contains(&row.decor_guid));
        RESULT_OK
    } else {
        RESULT_INVALID_REQUEST
    };
    sim.events.push(Event {
        name: EVENT.to_string(),
        args: vec![EventArg::Number(result)],
    });
    Ok(0)
}

/// VERIFIED (508-B): the call asks the shop, and the update event has no arguments.
fn refresh_refundable_decors(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.events.push(Event {
        name: "CATALOG_SHOP_REFUNDABLE_DECORS_UPDATED".to_string(),
        args: Vec::new(),
    });
    Ok(0)
}

/// VERIFIED (508-B): the call records the product and asks for the confirmation in the call; it
/// does not examine the shop.
fn start_housing_currency_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let product = read_public_id(state, 1)?;
    borrow_state_mut(state)?
        .secure_transfer
        .get_or_insert_default()
        .housing_vc_purchase_product_id = Some(f64::from(product));
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "SECURE_TRANSFER_HOUSING_CURRENCY_PURCHASE_CONFIRMATION",
        &[],
    )?;
    Ok(0)
}

fn push_refundable_decor(state: &mut LuaState, row: &RefundableDecor) -> Val {
    let result = push_table(state);
    set_text(state, result, "decorGUID", &row.decor_guid);
    set_text(state, result, "name", &row.name);
    set_text(state, result, "price", &row.price);
    table_set_static(
        state,
        result,
        "timeRemainingSeconds",
        Val::Num(row.time_remaining_seconds),
    );
    result
}

fn mount_visual(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    let visual = borrow_state(state)?
        .catalog_shop_products
        .observations
        .spell_visuals
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let result = create_table_with_fields(
        state,
        &[
            ("animID", visual.anim_id.map_or(Val::Nil, Val::Num)),
            (
                "spellVisualKitID",
                visual.spell_visual_kit_id.map_or(Val::Nil, Val::Num),
            ),
        ],
    );
    state.push(result);
    Ok(1)
}

fn balance(state: &mut LuaState) -> LuaResult<u32> {
    let code = String::from_stack(state, 1)?;
    let balance = borrow_state(state)?
        .catalog_shop_products
        .observations
        .balances
        .get(&code)
        .cloned();
    let result = balance.map_or(Val::Nil, |text| create_string(state, &text));
    state.push(result);
    Ok(1)
}

/// PTR has its own function in `ptr_purchase.rs`, which also takes "" for all currencies.
/// INFERRED: the shop answers after the call, with the supplied balance or with the failure event.
#[cfg(not(feature = "client-ptr"))]
fn refresh_balance(state: &mut LuaState) -> LuaResult<u32> {
    let code = String::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let balance = sim.catalog_shop_products.observations.balances.get(&code);
    let event = match balance.cloned() {
        Some(balance) => Event {
            name: "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE".to_string(),
            args: vec![EventArg::String(code), EventArg::String(balance)],
        },
        None => Event {
            name: "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE_FAILURE".to_string(),
            args: vec![EventArg::String(code)],
        },
    };
    sim.events.push(event);
    Ok(0)
}

/// The simulator has no payment service, so no product can be bought.
fn purchase_product(state: &mut LuaState) -> LuaResult<u32> {
    read_public_id(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// The simulator has no payment service: the documented call without results sends nothing.
fn confirm_housing_purchase(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Reports to the shop service have no results.
fn report_product(state: &mut LuaState) -> LuaResult<u32> {
    read_public_id(state, 1)?;
    Ok(0)
}

fn report_card(state: &mut LuaState) -> LuaResult<u32> {
    for argument in 1..=3 {
        f64::from_stack(state, argument)?;
    }
    Ok(0)
}

fn report_opt_out(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn included_in_bundle(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    let included = borrow_state(state)?
        .catalog_shop_products
        .bundle_children
        .values()
        .flatten()
        .any(|row| row.child_product_id == f64::from(id));
    state.push(Val::Bool(included));
    Ok(1)
}

fn housing_warning(state: &mut LuaState) -> LuaResult<u32> {
    let warning = borrow_state(state)?
        .catalog_shop_products
        .observations
        .show_housing_warning;
    state.push(Val::Bool(warning));
    Ok(1)
}
