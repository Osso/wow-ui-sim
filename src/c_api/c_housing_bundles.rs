//! One typed bundle store for getters, featured selection, and view actions.
//! Starts empty on the modern clients; the classic clients keep the simulator seed.
//! Keeps two legacy output extensions.

use std::collections::HashMap;

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set_static};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const SEEDED_BUNDLE_ID: i32 = 5001;

#[derive(Clone, Debug)]
pub struct HousingBundles {
    pub records: HashMap<i32, HousingBundleInfo>,
    /// Ordered references, not independent copies of bundle state.
    /// INFERRED: removed/missing records are omitted from featured results.
    pub featured_ids: Vec<i32>,
}

impl Default for HousingBundles {
    fn default() -> Self {
        if cfg!(modern_retail_api) {
            return Self {
                records: HashMap::new(),
                featured_ids: Vec::new(),
            };
        }
        Self {
            records: HashMap::from([(SEEDED_BUNDLE_ID, seeded_bundle())]),
            featured_ids: vec![SEEDED_BUNDLE_ID],
        }
    }
}

impl HousingBundles {
    /// The bundles that contain a decor, in ascending order.
    #[cfg(modern_retail_api)]
    pub(crate) fn ids_with_decor(&self, decor_id: i32) -> Vec<i32> {
        let has_decor = |bundle: &HousingBundleInfo| {
            let mut entries = bundle.decor_entries.iter();
            entries.any(|entry| entry.decor_id == f64::from(decor_id))
        };
        let mut ids: Vec<i32> = self
            .records
            .iter()
            .filter(|(_, bundle)| has_decor(bundle))
            .map(|(id, _)| *id)
            .collect();
        ids.sort_unstable();
        ids
    }
}

fn enabled() -> bool {
    true
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HousingBundleInfo {
    #[serde(rename = "productID")]
    pub product_id: f64,
    pub price: f64,
    #[serde(rename = "originalPrice", default)]
    pub original_price: Option<f64>,
    #[serde(rename = "nonDecorProducts", default)]
    pub non_decor_products: Vec<f64>,
    #[serde(rename = "decorEntries", default)]
    pub decor_entries: Vec<HousingBundleDecorEntryInfo>,
    #[serde(rename = "canPreview", default = "enabled")]
    pub can_preview: bool,
    /// Simulator compatibility extension; not a declared HousingBundleInfo field.
    #[serde(skip)]
    pub was_viewed: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HousingBundleDecorEntryInfo {
    #[serde(rename = "decorID")]
    pub decor_id: f64,
    pub quantity: f64,
}

fn seeded_bundle() -> HousingBundleInfo {
    HousingBundleInfo {
        product_id: f64::from(SEEDED_BUNDLE_ID),
        price: 500.0,
        original_price: None,
        non_decor_products: vec![],
        decor_entries: vec![
            HousingBundleDecorEntryInfo {
                decor_id: 1001.0,
                quantity: 1.0,
            },
            HousingBundleDecorEntryInfo {
                decor_id: 1002.0,
                quantity: 1.0,
            },
        ],
        can_preview: true,
        was_viewed: false,
    }
}

// Unconditional: replaces Lua publishers previously loaded on every profile.
pub(crate) fn register_c_housing_bundles(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_HousingCatalog")?;
    table_set_rust_fn_static(state, namespace, "GetBundleInfo", bundle_info)?;
    table_set_rust_fn_static(state, namespace, "GetFeaturedBundles", featured_bundles)?;
    // R88h162: both native builds test the raw featured collection count.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "HasFeaturedEntries", has_featured_entries)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "HousingMarketActionViewBundle",
        view_bundle,
    )?;
    let reports: [(&str, rilua::RustFn); 4] = [
        ("HousingMarketActionAddToCart", report_added_product),
        ("HousingMarketActionClearCart", report_cleared_cart),
        ("HousingMarketActionRemoveFromCart", report_product),
        ("HousingMarketActionViewInStore", report_product),
    ];
    for (name, function) in reports {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// The cart actions only read their arguments and send telemetry: no returns, no event, no change
/// of the cart (VERIFIED on Retail and Forever, clean-room answer 570).
fn report_product(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    Ok(0)
}

fn report_added_product(state: &mut LuaState) -> LuaResult<u32> {
    report_product(state)?;
    if stack_val(state, 2) == Val::Nil {
        return Err(rilua::runtime_error("withPreview is required"));
    }
    Ok(0)
}

fn report_cleared_cart(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn read_bundle_id(state: &mut LuaState) -> LuaResult<i32> {
    // INFERRED: public exact i32 selectors; no native coercion/secret parity.
    let Val::Num(number) = Val::from_stack(state, 1)? else {
        return Err(rilua::runtime_error(
            "housing bundle ID must be a public integer",
        ));
    };
    let id = number as i32;
    if f64::from(id) != number {
        return Err(rilua::runtime_error(
            "housing bundle ID is outside the integer input range",
        ));
    }
    Ok(id)
}

fn bundle_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_bundle_id(state)?;
    let record = borrow_state(state)?
        .housing_bundles
        .records
        .get(&id)
        .cloned();
    match record {
        Some(record) => {
            push_bundle(state, &record);
        }
        // Missing record returns the declared nullable result.
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn has_featured_entries(state: &mut LuaState) -> LuaResult<u32> {
    let available = !borrow_state(state)?.housing_bundles.featured_ids.is_empty();
    state.push(Val::Bool(available));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn supply_featured_bundle_ids(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let ids: Vec<i32> = serde_json::from_str(&input).map_err(|error| {
        rilua::runtime_error(format!("A_Admin.SetHousingFeaturedBundleIDs: {error}"))
    })?;
    borrow_state_mut(state)?.housing_bundles.featured_ids = ids;
    Ok(0)
}

fn featured_bundles(state: &mut LuaState) -> LuaResult<u32> {
    let records: Vec<_> = {
        let sim = borrow_state(state)?;
        let bundles = &sim.housing_bundles;
        bundles
            .featured_ids
            .iter()
            .filter_map(|id| bundles.records.get(id))
            .cloned()
            .collect()
    };
    let array = push_table(state);
    for (index, record) in records.iter().enumerate() {
        let row = push_bundle(state, record);
        set_table_array(state, array, (index + 1) as i64, row);
        state.top -= 1;
    }
    Ok(1)
}

fn view_bundle(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_bundle_id(state)?;
    let viewed = {
        let mut sim = borrow_state_mut(state)?;
        match sim.housing_bundles.records.get_mut(&id) {
            Some(record) => {
                record.was_viewed = true;
                true
            }
            None => false,
        }
    };
    // Retain the existing simulator boolean return, although the cached action
    // declaration lists no returns. Native restrictions/events are not modeled.
    state.push(Val::Bool(viewed));
    Ok(1)
}

fn push_table(state: &mut LuaState) -> Val {
    let table = create_table(state);
    state.push(table);
    table
}

fn attach_child(state: &mut LuaState, parent: Val, field: &'static str, child: Val) {
    table_set_static(state, parent, field, child);
    state.top -= 1;
}

// INFERRED: fresh deep snapshots, not native aliasing proof.
// Root each table on the VM stack before allocating descendants.
fn push_bundle(state: &mut LuaState, record: &HousingBundleInfo) -> Val {
    let row = push_table(state);
    table_set_static(state, row, "productID", Val::Num(record.product_id));
    table_set_static(state, row, "price", Val::Num(record.price));
    if let Some(price) = record.original_price {
        table_set_static(state, row, "originalPrice", Val::Num(price));
    }
    // Cached documentation: bundles containing non-decor items cannot preview.
    let can_preview = record.can_preview && record.non_decor_products.is_empty();
    table_set_static(state, row, "canPreview", Val::Bool(can_preview));
    table_set_static(state, row, "wasViewed", Val::Bool(record.was_viewed));
    let products = push_numbers(state, &record.non_decor_products);
    attach_child(state, row, "nonDecorProducts", products);
    let entries = push_decor_entries(state, &record.decor_entries);
    attach_child(state, row, "decorEntries", entries);
    let entry_ids = push_decor_ids(state, &record.decor_entries);
    attach_child(state, row, "entryIDs", entry_ids);
    row
}

fn push_numbers(state: &mut LuaState, numbers: &[f64]) -> Val {
    let array = push_table(state);
    for (index, number) in numbers.iter().enumerate() {
        set_table_array(state, array, (index + 1) as i64, Val::Num(*number));
    }
    array
}

fn push_decor_ids(state: &mut LuaState, entries: &[HousingBundleDecorEntryInfo]) -> Val {
    let array = push_table(state);
    for (index, entry) in entries.iter().enumerate() {
        set_table_array(state, array, (index + 1) as i64, Val::Num(entry.decor_id));
    }
    array
}

fn push_decor_entries(state: &mut LuaState, entries: &[HousingBundleDecorEntryInfo]) -> Val {
    let array = push_table(state);
    for (index, entry) in entries.iter().enumerate() {
        let row = push_table(state);
        table_set_static(state, row, "decorID", Val::Num(entry.decor_id));
        table_set_static(state, row, "quantity", Val::Num(entry.quantity));
        set_table_array(state, array, (index + 1) as i64, row);
        state.top -= 1;
    }
    array
}
