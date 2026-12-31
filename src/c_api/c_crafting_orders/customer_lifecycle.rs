//! Local customer order listing and cancellation. No remote orders are invented.
use super::*;
use crate::lua_api::event_callback_lists::container_invoker;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{table_get, val_to_string};
use crate::lua_api::script_helpers::protected_call_state;
use crate::lua_api::taint::keep_frame_taint;
use crate::lua_bridge::FromStack;
use rilua::Val;
use std::cmp::Ordering;

// Retail CraftingOrderUIDocumentation.lua:52,158,238,319 and ProfessionConstantsDocumentation.lua:78-175.
const ORDER_OK: f64 = 0.0;
const CANNOT_CANCEL: f64 = 5.0;
const CREATED: i32 = 2;
const CANCELED: i32 = 13;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let orders = crate::c_api::ensure_namespace(state, "C_CraftingOrders")?;
    table_set_rust_fn_static(state, orders, "ListMyOrders", list_my_orders)?;
    table_set_rust_fn_static(state, orders, "CancelOrder", cancel_order)?;
    table_set_rust_fn_static(state, orders, "GetCustomerOrders", customer_orders)?;
    table_set_rust_fn_static(
        state,
        orders,
        "RequestCustomerOrders",
        request_customer_orders,
    )
}

fn number(state: &mut LuaState, table: Val, field: &str) -> i32 {
    match table_get(state, table, field) {
        Val::Num(n) => n as i32,
        _ => 0,
    }
}
fn sort_info(state: &mut LuaState, table: Val) -> OrderSort {
    OrderSort {
        kind: number(state, table, "sortType"),
        reversed: table_get(state, table, "reversed") == Val::Bool(true),
    }
}
pub(super) fn sorts(state: &mut LuaState, request: Val) -> [OrderSort; 2] {
    ["primarySort", "secondarySort"].map(|key| {
        let sort = table_get(state, request, key);
        sort_info(state, sort)
    })
}
pub(super) fn invoke_request(state: &mut LuaState, request: Val, args: &[Val]) -> LuaResult<u32> {
    let callback = table_get(state, request, "callback");
    let invoke = container_invoker(state, callback)
        .ok_or_else(|| runtime_error("expected crafting order request callback"))?;
    let mut arguments = vec![callback];
    arguments.extend_from_slice(args);
    keep_frame_taint(state, |state| {
        protected_call_state(state, invoke, &arguments)
    })
    .map_err(|error| {
        runtime_error(
            val_to_string(state, error).unwrap_or_else(|| "crafting order callback failed".into()),
        )
    })?;
    dispatch_event_now(state, "CRAFTINGORDERS_CAN_REQUEST", &[])?;
    Ok(0)
}
fn list_my_orders(state: &mut LuaState) -> LuaResult<u32> {
    let request = stack_val(state, 1);
    let offset = number(state, request, "offset");
    let sort = sorts(state, request);
    borrow_state_mut(state)?.crafting.reagents.my_order_sort = Some(sort);
    invoke_request(
        state,
        request,
        &[
            Val::Num(ORDER_OK),
            Val::Bool(false),
            Val::Num(f64::from(offset)),
            Val::Bool(true),
        ],
    )
}
pub(super) fn read_order_id(state: &LuaState) -> LuaResult<u32> {
    // BigUInteger IDs are decimal strings in the existing crafting order DTO.
    if let Some(id) = val_to_string(state, stack_val(state, 1)) {
        return id
            .parse()
            .map_err(|_| runtime_error("invalid crafting order ID"));
    }
    u32::from_stack(state, 1)
}

fn cancel_order(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_order_id(state)?;
    let result = {
        let mut sim = borrow_state_mut(state)?;
        let inputs = &mut sim.crafting.reagents;
        let own = !inputs.crafter_professions.contains_key(&id);
        match inputs.orders.get_mut(&id) {
            Some(order) if order.details.order_state == CREATED && own => {
                order.details.order_state = CANCELED;
                ORDER_OK
            }
            _ => CANNOT_CANCEL,
        }
    };
    dispatch_event_now(
        state,
        "CRAFTINGORDERS_ORDER_CANCEL_RESPONSE",
        &[Val::Num(result)],
    )?;
    Ok(0)
}
fn request_customer_orders(state: &mut LuaState) -> LuaResult<u32> {
    let request = stack_val(state, 1);
    let ability = number(state, request, "selectedSkillLineAbility");
    let kind = number(state, request, "orderType");
    let offset = number(state, request, "offset");
    let sort = sorts(state, request);
    borrow_state_mut(state)?
        .crafting
        .reagents
        .customer_order_request = Some(CustomerOrderRequest {
        ability,
        kind,
        sort,
    });
    invoke_request(
        state,
        request,
        &[
            Val::Num(ORDER_OK),
            Val::Num(f64::from(kind)),
            Val::Bool(false),
            Val::Bool(false),
            Val::Num(f64::from(offset)),
            Val::Bool(true),
        ],
    )
}
fn customer_orders(state: &mut LuaState) -> LuaResult<u32> {
    let records = {
        let sim = borrow_state(state)?;
        let inputs = &sim.crafting.reagents;
        inputs
            .customer_order_request
            .map_or_else(Vec::new, |request| {
                let mut rows: Vec<_> = inputs
                    .orders
                    .values()
                    .filter(|order| {
                        order.request.order_type == request.kind
                            && order.request.skill_line_ability_id == request.ability
                            && order.details.order_state == CREATED
                    })
                    .cloned()
                    .collect();
                sort_orders(&mut rows, request.sort);
                rows
            })
    };
    let table = crafting_tables::orders(state, &records);
    state.push(table);
    Ok(1)
}
fn recipe_name(order: &CraftingOrder) -> &'static str {
    crate::lua_api::globals::profession_data::get_recipe(order.recipe_id)
        .map_or("", |recipe| recipe.name)
}
fn compare_orders(left: &CraftingOrder, right: &CraftingOrder, sort: OrderSort) -> Ordering {
    // Actual enum values; bucket-specific sorts do not apply to individual orders.
    let order = match sort.kind {
        0 => recipe_name(left).cmp(recipe_name(right)),
        4 => left.reagents.len().cmp(&right.reagents.len()),
        5 => left.request.tip_amount.total_cmp(&right.request.tip_amount),
        6 => left
            .details
            .expiration_time
            .total_cmp(&right.details.expiration_time),
        7 => left.details.order_state.cmp(&right.details.order_state),
        _ => Ordering::Equal,
    };
    if sort.reversed {
        order.reverse()
    } else {
        order
    }
}
pub(super) fn sort_orders(rows: &mut [CraftingOrder], sort: [OrderSort; 2]) {
    rows.sort_by(|a, b| compare_orders(a, b, sort[0]).then_with(|| compare_orders(a, b, sort[1])));
}
