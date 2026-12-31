//! Decor products of the housing market. The host supplies the answer of the shop service.
use super::decor_identity::DECOR_ENTRY_TYPE;
use super::input::read_public_integer;
use crate::c_api::c_housing_bundles::HousingBundleInfo;
use crate::c_api::helpers::{
    allocate_lua_value_from_json, bad_argument, checked, ensure_namespace,
};
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::{LuaResult, RustFn, Val, runtime_error, vm::state::LuaState};
use serde_json::{Value, json};
use sim_housing_state::market::{MarketProduct, MarketProducts};

#[derive(Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
struct MarketInput {
    products: Vec<MarketProduct>,
    #[serde(rename = "featuredProductIDs")]
    featured_products: Vec<i32>,
    bundles: Vec<HousingBundleInfo>,
    #[serde(rename = "featuredBundleIDs")]
    featured_bundles: Vec<i32>,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingMarketProducts", supply_products)
}

fn supply_products(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let reject = |error: String| runtime_error(format!("SetHousingMarketProducts: {error}"));
    let input: MarketInput = serde_json::from_str(&json).map_err(|err| reject(err.to_string()))?;
    let products = MarketProducts::new(input.products, input.featured_products).map_err(reject)?;
    let mut sim = borrow_state_mut(state)?;
    sim.housing.market_products = products;
    sim.housing_bundles.featured_ids = input.featured_bundles;
    sim.housing_bundles.records = input
        .bundles
        .into_iter()
        .map(|bundle| (bundle.product_id as i32, bundle))
        .collect();
    Ok(0)
}

// Retail and Forever HousingCatalogUIDocumentation.lua: HousingFeaturedSmallProductInfo,
// HousingMarketInfo.
pub(in crate::c_api::c_housing) fn register(state: &mut LuaState) -> LuaResult<()> {
    let catalog = ensure_namespace(state, "C_HousingCatalog")?;
    let functions: [(&str, RustFn); 8] = [
        ("GetFeaturedSmallProducts", featured_products),
        ("GetMarketInfoForDecor", decor_market_info),
        ("HousingMarketActionAddToCart", report_addition),
        ("HousingMarketActionClearCart", report_action::<()>),
        ("HousingMarketActionRemoveFromCart", report_action::<i32>),
        ("HousingMarketActionViewInStore", report_action::<i32>),
        ("RequestHousingMarketInfoRefresh", checked::<()>),
        ("RequestHousingMarketRefundInfo", checked::<()>),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, catalog, name, function)?;
    }
    Ok(())
}

/// VERIFIED (clean-room answer 570): a market action only reports to the telemetry of the
/// client. The cart is Lua state of `Blizzard_HousingMarketCart`. A tainted caller is refused
/// before the arguments are read.
fn report_action<A: FromStack>(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    checked::<A>(state)
}

/// VERIFIED: `withPreview` takes each value but nil.
fn report_addition(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    i32::from_stack(state, 1)?;
    if stack_val(state, 2) == Val::Nil {
        let function = "HousingMarketActionAddToCart";
        return Err(bad_argument(2, function, "boolean expected, got nil"));
    }
    Ok(0)
}

fn featured_products(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?
        .housing
        .market_products
        .featured()
        .map(featured_row)
        .collect();
    let value = allocate_lua_value_from_json(state, &Value::Array(rows));
    state.push(value);
    Ok(1)
}

fn featured_row(product: &MarketProduct) -> Value {
    let mut row = json!({
        "entryVariantID": {
            "recordID": product.decor_id,
            "entryType": DECOR_ENTRY_TYPE,
            "variantIdentifier": product.variant_identifier,
        },
        "productID": product.product_id,
        "price": product.price,
        "canPreview": product.can_preview,
    });
    if let Some(price) = product.original_price {
        row["originalPrice"] = json!(price);
    }
    row
}

fn decor_market_info(state: &mut LuaState) -> LuaResult<u32> {
    let decor_id = read_public_integer(Val::from_stack(state, 1)?, "decorID")?;
    let info = {
        let sim = borrow_state(state)?;
        sim.housing
            .market_products
            .for_decor(decor_id)
            .map(|product| {
                json!({
                    "price": product.price,
                    "productID": product.product_id,
                    "bundleIDs": sim.housing_bundles.ids_with_decor(decor_id),
                })
            })
    };
    let value = info.map_or(Val::Nil, |info| allocate_lua_value_from_json(state, &info));
    state.push(value);
    Ok(1)
}
