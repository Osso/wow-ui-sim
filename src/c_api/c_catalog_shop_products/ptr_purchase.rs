//! The purchase functions of the PTR shop. The simulator has no shop service: a purchase ends at the
//! confirmation. See `docs/specs/ptr-functions.md`.

use super::{CatalogShopProducts, read_public_id};
use crate::c_api::crafting_input::{integer, read_array};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{closure::RustFn, gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

const METHODS: &[(&str, RustFn)] = &[
    ("BypassAchievementRequirement", bypass_achievement),
    ("ConfirmVCProductPurchase", confirm_currency_purchase),
    ("GetSelectionGroupInfo", selection_groups),
    ("IsFinishedLoadingVirtualCurrencies", balances_are_loaded),
    (
        "PurchaseProductWithSelectedProducts",
        purchase_with_selection,
    ),
    ("RefreshVirtualCurrencyBalance", refresh_balance),
    (
        "ShouldDisplayUsesTemporaryCharactersWarningText",
        temporary_characters_warning,
    ),
];

/// The currency codes that the shop UI asked for.
#[derive(Clone, Debug, Default)]
pub struct BalanceRequests {
    requested: BTreeSet<String>,
    received: BTreeSet<String>,
    waiting: Vec<String>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for &(name, function) in METHODS {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// VERIFIED (answer 646): always false.
fn bypass_achievement(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// VERIFIED (answer 646): false for an unknown product. The three product types with the warning are
/// not known, so a known product has none.
fn temporary_characters_warning(state: &mut LuaState) -> LuaResult<u32> {
    read_public_id(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// VERIFIED (answer 646): true for each known product; it does not say that the purchase succeeded.
fn purchase_with_selection(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    let is_known = borrow_state(state)?
        .catalog_shop_products
        .products
        .contains_key(&id);
    state.push(Val::Bool(is_known));
    Ok(1)
}

/// VERIFIED (answer 646): empty for an unknown product. The products of the simulator have no groups.
fn selection_groups(state: &mut LuaState) -> LuaResult<u32> {
    read_public_id(state, 1)?;
    let groups = create_table(state);
    state.push(groups);
    Ok(1)
}

/// `RefreshVirtualCurrencyBalance(code)`. The stock shop gives "" for all currencies.
fn refresh_balance(state: &mut LuaState) -> LuaResult<u32> {
    let code = String::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let shop = &mut sim.catalog_shop_products;
    let codes: Vec<String> = if code.is_empty() {
        shop.observations.balances.keys().cloned().collect()
    } else {
        vec![code]
    };
    let requests = &mut shop.balance_requests;
    requests.requested.extend(codes.iter().cloned());
    requests.waiting.extend(codes);
    Ok(0)
}

/// The shop answers the requests before this call. INFERRED: a currency without a balance gets the
/// failure event, and it stays requested.
pub(crate) fn deliver_balances(state: &mut LuaState) -> LuaResult<()> {
    let waiting = {
        let mut sim = borrow_state_mut(state)?;
        std::mem::take(&mut sim.catalog_shop_products.balance_requests.waiting)
    };
    for code in waiting {
        let balance = receive_balance(state, &code)?;
        let mut arguments = vec![create_string(state, &code)];
        let event = match balance {
            Some(balance) => {
                arguments.push(create_string(state, &balance));
                "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE"
            }
            None => "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE_FAILURE",
        };
        dispatch_event_now(state, event, &arguments)?;
    }
    Ok(())
}

fn receive_balance(state: &LuaState, code: &str) -> LuaResult<Option<String>> {
    let mut sim = borrow_state_mut(state)?;
    let shop = &mut sim.catalog_shop_products;
    let balance = shop.observations.balances.get(code).cloned();
    if balance.is_some() {
        shop.balance_requests.received.insert(code.to_owned());
    }
    Ok(balance)
}

/// VERIFIED (answer 646): true when each requested balance came; the requests are then forgotten.
fn balances_are_loaded(state: &mut LuaState) -> LuaResult<u32> {
    let is_loaded = {
        let mut sim = borrow_state_mut(state)?;
        let requests = &mut sim.catalog_shop_products.balance_requests;
        let is_loaded =
            !requests.requested.is_empty() && requests.requested.is_subset(&requests.received);
        if is_loaded {
            requests.requested.clear();
        }
        is_loaded
    };
    state.push(Val::Bool(is_loaded));
    Ok(1)
}

/// `Blizzard_SecureTransferUI` asks for the confirmation and reads the first product back with
/// `C_SecureTransfer.GetVCPurchaseProductID`. VERIFIED (answer 646): nothing happens unless the known
/// products have a price above 0 together. INFERRED: the event.
fn confirm_currency_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let list = Val::from_stack(state, 1)?;
    let products = read_array(state, list)?
        .into_iter()
        .map(|product| integer(product, "product ID", 1))
        .collect::<LuaResult<Vec<_>>>()?;
    let total = total_price(&borrow_state(state)?.catalog_shop_products, &products);
    let Some(&first) = products.first().filter(|_| total > 0.0) else {
        return Ok(0);
    };
    borrow_state_mut(state)?
        .secure_transfer
        .get_or_insert_default()
        .vc_purchase_product_id = Some(f64::from(first));
    dispatch_event_now(state, "SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE", &[])?;
    Ok(0)
}

/// The price of a product is a text, for example "10".
fn total_price(shop: &CatalogShopProducts, products: &[i32]) -> f64 {
    products
        .iter()
        .filter_map(|id| shop.products.get(id)?.price.parse::<f64>().ok())
        .sum()
}
