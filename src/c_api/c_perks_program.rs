//! Supplied Perks Program catalog, currency, and chest reward state.
//!
//! INFERRED R88ep: response event names and order are unknown; eligible
//! simulator requests emit the consumer refresh events.

use super::helpers::allocate_lua_value_from_json;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table, registry_get,
    registry_set, table_get_static, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

/// INFERRED R88ep: the unsupplied account state is unknown. The simulator uses
/// an empty catalog, zero currency, and disabled request conditions by default.
#[derive(Debug, Default)]
pub(crate) struct PerksProgramState {
    vendor_items: Vec<serde_json::Value>,
    #[cfg(feature = "client-wowforever")]
    pub(super) categories: Vec<super::c_perks_categories::SuppliedCategory>,
    currency_amount: i64,
    pending_chest_rewards: Vec<serde_json::Value>,
    feature_enabled: bool,
    client_available: bool,
    frozen_item: Option<u32>,
    dragged_item: Option<u32>,
    attack_toggle: bool,
    mount_toggle: bool,
    requests: Vec<serde_json::Value>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // INFERRED R88ep: API documentation declares table results, but native result
    // shapes remain unknown. Forever declares vendor IDs; no handler was found.
    let namespace = super::ensure_namespace(state, "C_PerksProgram")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAvailableVendorItemIDs",
        read_vendor_item_ids,
    )?;
    table_set_rust_fn_static(state, namespace, "GetVendorItemInfo", find_vendor_item_info)?;
    table_set_rust_fn_static(state, namespace, "GetCurrencyAmount", read_currency_amount)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPendingChestRewards",
        read_pending_chest_rewards,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "RequestPendingChestRewards",
        request_pending_chest_rewards,
    )?;
    register_frozen_item_queries(state, namespace)?;
    register_interaction(state, namespace)
}

fn register_frozen_item_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Retail {
        return Ok(());
    }
    // PerksProgramDocumentation.lua:61–79,205–241; native held-state lifecycle UNKNOWN.
    for (name, handler) in [
        (
            "GetFrozenPerksVendorItemInfo",
            frozen_item_info as rilua::RustFn,
        ),
        ("GetDraggedPerksVendorItem", dragged_item),
        ("IsFrozenPerksVendorItem", is_frozen_item),
        ("GetPerksProgramItemDisplayInfo", vendor_display_info),
        ("PickupPerksVendorItem", pickup_vendor_item),
        ("ResetHeldItemDragAndDrop", reset_held_item),
    ] {
        table_set_rust_fn_static(state, namespace, name, handler)?;
    }
    Ok(())
}

fn frozen_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = {
        let sim = borrow_state(state)?;
        let model = &sim.perks_program;
        model
            .frozen_item
            .and_then(|id| {
                model
                    .vendor_items
                    .iter()
                    .find(|item| vendor_item_id(item) == Some(id))
            })
            .cloned()
    };
    let Some(info) = info else { return Ok(0) };
    push_vendor_item_info(state, &info)
}

fn is_frozen_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let frozen = borrow_state(state)?.perks_program.frozen_item == Some(id);
    state.push(Val::Bool(frozen));
    Ok(1)
}

// All four display fields are optional in the pinned Retail documentation.
fn vendor_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let info = borrow_state(state)?
        .perks_program
        .vendor_items
        .iter()
        .find(|item| vendor_item_id(item) == Some(id))
        .and_then(|item| item.get("displayInfo"))
        .cloned();
    let value = match info {
        Some(info) => allocate_lua_value_from_json(state, &info),
        None => create_table(state),
    };
    state.push(value);
    Ok(1)
}

fn vendor_item_id(item: &serde_json::Value) -> Option<u32> {
    u32::try_from(item.get("perksVendorItemID")?.as_u64()?).ok()
}

fn dragged_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.perks_program.dragged_item.unwrap_or(0);
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn pickup_vendor_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let model = &mut sim.perks_program;
    model.dragged_item = model
        .vendor_items
        .iter()
        .any(|item| vendor_item_id(item) == Some(id))
        .then_some(id);
    Ok(0)
}

fn reset_held_item(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.perks_program.dragged_item = None;
    Ok(0)
}

fn set_frozen_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<u32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.perks_program.frozen_item = id;
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    register_interaction_admin(builder)?
        .set_function("SetPerksProgramVendorItems", set_vendor_items)?
        .set_function("SetPerksProgramCurrencyAmount", set_currency_amount)?
        .set_function("SetPerksProgramFeatureEnabled", set_feature_enabled)?
        .set_function("SetPerksProgramClientAvailable", set_client_available)?
        .set_function("SetPerksProgramFrozenItem", set_frozen_item)?
        .set_function(
            "SetPerksProgramPendingChestRewards",
            set_pending_chest_rewards,
        )
}

fn read_vendor_item_ids(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED R88ep (Retail): no arguments; IDs come from runtime Perks state.
    // INFERRED R88ep: expose them with the documented table result shape.
    let vendor_items = borrow_state(state)?.perks_program.vendor_items.clone();
    let values = vendor_items
        .iter()
        .filter_map(|item| {
            item.get("perksVendorItemID")
                .and_then(serde_json::Value::as_f64)
        })
        .map(Val::Num)
        .collect();
    push_sequence(state, values)
}

fn find_vendor_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let vendor_item_id = f64::from_stack(state, 1)?;
    let vendor_items = borrow_state(state)?.perks_program.vendor_items.clone();
    let info = vendor_items.iter().find(|item| {
        item.get("perksVendorItemID")
            .and_then(serde_json::Value::as_f64)
            == Some(vendor_item_id)
    });
    match info {
        Some(info) => push_vendor_item_info(state, info),
        None => Ok(0),
    }
}

fn push_vendor_item_info(state: &mut LuaState, item: &serde_json::Value) -> LuaResult<u32> {
    let value = allocate_lua_value_from_json(state, item);
    if ACTIVE == ClientProfile::Retail
        && let Some(id) = vendor_item_id(item)
    {
        let cache = vendor_price_projections(state);
        state.gc.tables.get_mut(cache).unwrap().raw_set(
            value,
            Val::Num(f64::from(id)),
            &state.gc.string_arena,
        )?;
        state.gc.barrier_back(cache);
    }
    state.push(value);
    Ok(1)
}

const PRICE_PROJECTIONS: &str = "__wow_perks_price_projections";

fn vendor_price_projections(state: &mut LuaState) -> GcRef<Table> {
    if let Val::Table(cache) = registry_get(state, PRICE_PROJECTIONS) {
        return cache;
    }
    let Val::Table(cache) = create_table(state) else {
        unreachable!()
    };
    let Val::Table(metatable) = create_table(state) else {
        unreachable!()
    };
    let weak_keys = create_string(state, "k");
    table_set_static(state, Val::Table(metatable), "__mode", weak_keys);
    state
        .gc
        .tables
        .get_mut(cache)
        .unwrap()
        .set_metatable(Some(metatable));
    registry_set(state, PRICE_PROJECTIONS, Val::Table(cache));
    cache
}

// The original cart retains the returned record after a catalog refresh.
// Reprice live records by listing ID without retaining dead Lua tables.
fn refresh_vendor_price_projections(state: &mut LuaState, items: &[serde_json::Value]) {
    let Val::Table(cache) = registry_get(state, PRICE_PROJECTIONS) else {
        return;
    };
    let records = state.gc.tables.get(cache).unwrap().hash_entries();
    for (record, id) in records {
        let Val::Num(id) = id else { continue };
        if let Some(item) = items
            .iter()
            .find(|item| vendor_item_id(item) == Some(id as u32))
        {
            for key in ["price", "originalPrice"] {
                let value = item
                    .get(key)
                    .and_then(serde_json::Value::as_f64)
                    .map_or(Val::Nil, Val::Num);
                table_set_static(state, record, key, value);
            }
        }
    }
}

fn read_currency_amount(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED R88ep: no arguments; publish one integer, or zero without an owner/player.
    let amount = borrow_state(state)?.perks_program.currency_amount;
    state.push(Val::Num(amount as f64));
    Ok(1)
}

fn read_pending_chest_rewards(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED R88ep: the getter reads runtime state; the exact Lua payload is unknown.
    // INFERRED R88ep: use the documented table shape for supplied records.
    let rewards = borrow_state(state)?
        .perks_program
        .pending_chest_rewards
        .clone();
    push_json_sequence(state, &rewards)
}

fn request_pending_chest_rewards(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED R88ep: no arguments and zero returns. Retail requires a connection;
    // Forever also requires the Perks feature to be enabled.
    let (feature_enabled, client_available) = {
        let state = borrow_state(state)?;
        (
            state.perks_program.feature_enabled,
            state.perks_program.client_available,
        )
    };
    if !client_available {
        return Ok(0);
    }
    if ACTIVE == ClientProfile::WowForever && !feature_enabled {
        return Ok(0);
    }

    // INFERRED R88ep: native response event and order are unknown.
    dispatch_event(state, "CHEST_REWARDS_UPDATED_FROM_SERVER")?;
    dispatch_event(state, "PERKS_PROGRAM_DATA_REFRESH")?;
    Ok(0)
}

fn set_vendor_items(state: &mut LuaState) -> LuaResult<u32> {
    let items = read_json_array(state, 1, "Perks Program vendor items")?;
    refresh_vendor_price_projections(state, &items);
    borrow_state_mut(state)?.perks_program.vendor_items = items;
    // INFERRED R88ep: notify the vendor consumer after supplied catalog changes.
    dispatch_event(state, "PERKS_PROGRAM_DATA_REFRESH")?;
    if ACTIVE == ClientProfile::Retail {
        publish_cart_price_refresh(state)?;
    }
    Ok(0)
}

fn publish_cart_price_refresh(state: &mut LuaState) -> LuaResult<()> {
    let count = current_cart_size(state);
    if count == 0 {
        return Ok(());
    }
    // The original cart recalculates its quote and purchase control on UpdateCart.
    let registry = super::global_val(state, "EventRegistry");
    let trigger = table_get_static(state, registry, "TriggerEvent");
    let event = create_string(state, "PerksProgram.UpdateCart");
    call_function_state(state, trigger, &[registry, event, Val::Num(count as f64)])?;
    Ok(())
}

fn current_cart_size(state: &mut LuaState) -> usize {
    let panel = super::global_val(state, "PerksProgramFrame");
    let products = table_get_static(state, panel, "ProductsFrame");
    let cart = table_get_static(state, products, "PerksProgramShoppingCartFrame");
    let Val::Table(items) = table_get_static(state, cart, "cartItems") else {
        return 0;
    };
    state
        .gc
        .tables
        .get(items)
        .unwrap()
        .len(&state.gc.string_arena)
}

fn set_currency_amount(state: &mut LuaState) -> LuaResult<u32> {
    let amount = i64::from_stack(state, 1)?;
    let previous = {
        let mut sim = borrow_state_mut(state)?;
        let previous = sim.perks_program.currency_amount;
        sim.perks_program.currency_amount = amount;
        previous
    };
    // INFERRED R88ep: update the currency consumer with old and new amounts.
    crate::lua_api::globals::lfg_list::fire_event_with_args(
        state,
        "PERKS_PROGRAM_CURRENCY_REFRESH",
        vec![Val::Num(previous as f64), Val::Num(amount as f64)],
    )?;
    Ok(0)
}

fn set_feature_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.perks_program.feature_enabled = enabled;
    Ok(0)
}

fn set_client_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.perks_program.client_available = available;
    Ok(0)
}

fn set_pending_chest_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let rewards = read_json_array(state, 1, "Perks Program pending chest rewards")?;
    borrow_state_mut(state)?.perks_program.pending_chest_rewards = rewards;
    // INFERRED R88ep: notify the pending reward consumer after supplied data changes.
    dispatch_event(state, "CHEST_REWARDS_UPDATED_FROM_SERVER")?;
    Ok(0)
}

fn read_json_array(
    state: &LuaState,
    index: i32,
    description: &str,
) -> LuaResult<Vec<serde_json::Value>> {
    let input = String::from_stack(state, index)?;
    let value: serde_json::Value = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("invalid {description} JSON: {error}")))?;
    value
        .as_array()
        .cloned()
        .ok_or_else(|| runtime_error(format!("{description} must be a JSON array")))
}

fn dispatch_event(state: &mut LuaState, event: &'static str) -> LuaResult<()> {
    crate::lua_api::globals::lfg_list::fire_event_with_args(state, event, Vec::new())
}

fn push_sequence(state: &mut LuaState, values: Vec<Val>) -> LuaResult<u32> {
    let sequence = create_table(state);
    let Val::Table(table) = sequence else {
        unreachable!("new Lua table must be a table")
    };
    for (index, value) in values.into_iter().enumerate() {
        crate::lua_api::methods::table_set_num(state, table, (index + 1) as f64, value);
    }
    state.push(sequence);
    Ok(1)
}

fn push_json_sequence(state: &mut LuaState, values: &[serde_json::Value]) -> LuaResult<u32> {
    let sequence = create_table(state);
    let Val::Table(table) = sequence else {
        unreachable!("new Lua table must be a table")
    };
    for (index, value) in values.iter().enumerate() {
        let value = allocate_lua_value_from_json(state, value);
        crate::lua_api::methods::table_set_num(state, table, (index + 1) as f64, value);
    }
    state.push(sequence);
    Ok(1)
}

// Retail and Forever PerksProgramDocumentation.lua:11–15,104–240.
fn register_interaction(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, handler) in [
        ("ClearFrozenPerksVendorItem", clear_frozen as rilua::RustFn),
        ("CloseInteraction", close_interaction),
        ("GetTimeRemaining", time_remaining),
        ("GetVendorItemInfoRefundTimeLeft", refund_remaining),
        ("IsAttackAnimToggleEnabled", attack_toggle),
        ("IsMountSpecialAnimToggleEnabled", mount_toggle),
        ("ItemSelectedTelemetry", selected_item),
        ("RequestCartCheckout", checkout),
        ("RequestPurchase", purchase),
        ("RequestRefund", refund),
        ("SetFrozenPerksVendorItem", freeze_dragged),
    ] {
        table_set_rust_fn_static(state, namespace, name, handler)?;
    }
    Ok(())
}

fn register_interaction_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPerksProgramAnimationToggles", set_animation_toggles)?
        .set_function("SetPerksProgramDraggedItem", set_dragged_item)?
        .set_function("GetPerksProgramRequests", read_requests)
}

fn set_animation_toggles(state: &mut LuaState) -> LuaResult<u32> {
    let attack = bool::from_stack(state, 1)?;
    let mount = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.perks_program.attack_toggle = attack;
    sim.perks_program.mount_toggle = mount;
    Ok(0)
}

fn set_dragged_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<u32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.perks_program.dragged_item = id;
    Ok(0)
}

fn read_requests(state: &mut LuaState) -> LuaResult<u32> {
    let requests = borrow_state(state)?.perks_program.requests.clone();
    push_json_sequence(state, &requests)
}

fn time_remaining(state: &mut LuaState) -> LuaResult<u32> {
    read_item_time(state, "timeRemaining")
}

fn refund_remaining(state: &mut LuaState) -> LuaResult<u32> {
    read_item_time(state, "refundTimeRemaining")
}

fn read_item_time(state: &mut LuaState, field: &str) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let time = borrow_state(state)?
        .perks_program
        .vendor_items
        .iter()
        .find(|item| vendor_item_id(item) == Some(id))
        .and_then(|item| item.get(field))
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    state.push(Val::Num(time));
    Ok(1)
}

fn attack_toggle(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.perks_program.attack_toggle;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn mount_toggle(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.perks_program.mount_toggle;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn freeze_dragged(state: &mut LuaState) -> LuaResult<u32> {
    let id = {
        let mut sim = borrow_state_mut(state)?;
        let model = &mut sim.perks_program;
        let Some(id) = model.dragged_item.take() else {
            return Ok(0);
        };
        if !model
            .vendor_items
            .iter()
            .any(|item| vendor_item_id(item) == Some(id))
        {
            return Ok(0);
        }
        model.frozen_item = Some(id);
        id
    };
    notify_item(state, "PERKS_PROGRAM_SET_FROZEN_ITEM", id)?;
    Ok(0)
}

fn clear_frozen(state: &mut LuaState) -> LuaResult<u32> {
    let old = borrow_state_mut(state)?.perks_program.frozen_item.take();
    if old.is_some() {
        dispatch_event(state, "PERKS_PROGRAM_DATA_REFRESH")?;
    }
    Ok(0)
}

fn close_interaction(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.perks_program.dragged_item = None;
    dispatch_event(state, "PERKS_PROGRAM_CLOSE")?;
    Ok(0)
}

fn notify_item(state: &mut LuaState, event: &'static str, id: u32) -> LuaResult<()> {
    crate::lua_api::globals::lfg_list::fire_event_with_args(
        state,
        event,
        vec![Val::Num(f64::from(id))],
    )
}

fn selected_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    record_request(state, "selection", vec![id])?;
    Ok(0)
}

fn purchase(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    request_items(state, "purchase", vec![id])
}

fn refund(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    request_items(state, "refund", vec![id])
}

fn checkout(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Table(table) = Val::from_stack(state, 1)? else {
        return Err(runtime_error("expected a vendor ID array"));
    };
    let ids = state
        .gc
        .tables
        .get(table)
        .ok_or_else(|| runtime_error("invalid vendor ID array"))?
        .array_slice()
        .iter()
        .copied()
        .take_while(|v| !matches!(v, Val::Nil))
        .map(|value| match value {
            Val::Num(n) if n >= 0.0 && n <= u32::MAX as f64 && n.fract() == 0.0 => Ok(n as u32),
            _ => Err(runtime_error("invalid vendor ID")),
        })
        .collect::<LuaResult<Vec<_>>>()?;
    if !cart_total_fits_wallet(&borrow_state(state)?.perks_program, &ids) {
        return Ok(0);
    }
    request_items(state, "checkout", ids)
}

// INFERRED: a checkout must fit the current wallet at submission.
fn cart_total_fits_wallet(model: &PerksProgramState, ids: &[u32]) -> bool {
    let total = ids.iter().try_fold(0u64, |total, id| {
        let item = model
            .vendor_items
            .iter()
            .find(|item| vendor_item_id(item) == Some(*id))?;
        total.checked_add(item.get("price")?.as_u64()?)
    });
    let Ok(balance) = u64::try_from(model.currency_amount) else {
        return false;
    };
    total.is_some_and(|total| total <= balance)
}

fn record_request(state: &mut LuaState, kind: &str, ids: Vec<u32>) -> LuaResult<()> {
    borrow_state_mut(state)?
        .perks_program
        .requests
        .push(serde_json::json!({"kind": kind, "itemIDs": ids}));
    Ok(())
}

// INFERRED: submissions are pending until a supplied server snapshot replaces them.
fn request_items(state: &mut LuaState, kind: &str, ids: Vec<u32>) -> LuaResult<u32> {
    {
        let sim = borrow_state(state)?;
        let model = &sim.perks_program;
        if !model.client_available
            || ids.is_empty()
            || !ids.iter().all(|id| eligible_item(model, *id, kind))
        {
            return Ok(0);
        }
    }
    record_request(state, kind, ids.clone())?;
    for id in ids {
        mark_pending(state, id)?;
        notify_item(state, "PERKS_PROGRAM_DATA_SPECIFIC_ITEM_REFRESH", id)?;
    }
    Ok(0)
}

fn eligible_item(model: &PerksProgramState, id: u32, kind: &str) -> bool {
    model.vendor_items.iter().any(|item| {
        vendor_item_id(item) == Some(id)
            && item
                .get("isPurchasePending")
                .and_then(serde_json::Value::as_bool)
                != Some(true)
            && if kind == "refund" {
                item.get("refundable").and_then(serde_json::Value::as_bool) == Some(true)
            } else {
                item.get("purchased").and_then(serde_json::Value::as_bool) == Some(false)
            }
    })
}

fn mark_pending(state: &mut LuaState, id: u32) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(item) = sim
        .perks_program
        .vendor_items
        .iter_mut()
        .find(|item| vendor_item_id(item) == Some(id))
    {
        item["isPurchasePending"] = serde_json::Value::Bool(true);
    }
    Ok(())
}
