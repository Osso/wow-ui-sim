//! INFERRED: local catalog read projections over explicit host snapshots.
use super::*;
use crate::lua_api::methods::{borrow_state_mut, create_table_with_fields};
use crate::lua_bridge::TableBuilder;
use rilua::vm::{closure::RustFn, gc::arena::GcRef, table::Table};
use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogObservations {
    balances: HashMap<String, String>,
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
    ("ShouldShowHousingWarning", housing_warning),
];

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for &(name, function) in METHODS {
        table_set_rust_fn_static(state, ns, name, function)?;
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
