//! Simulator-local crafter operations on host-designated external orders.
use super::*;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{create_string, table_get};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::Val;

// VERIFIED: ProfessionConstantsDocumentation.lua, CraftingOrderState and CraftingOrderResult.
const CREATED: i32 = 2;
const CLAIMED: i32 = 4;
const REJECTED: i32 = 6;
const FULFILLED: i32 = 11;
const OK: i32 = 0;
const CANNOT_CLAIM_OWN: i32 = 7;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::super::ensure_namespace(state, "C_CraftingOrders")?;
    for (name, function) in [
        ("ClaimOrder", claim as fn(&mut LuaState) -> LuaResult<u32>),
        ("ReleaseOrder", release),
        ("RejectOrder", reject),
        ("FulfillOrder", fulfill),
        ("RequestCrafterOrders", request_orders),
        ("GetCrafterOrders", get_orders),
        ("GetClaimedOrder", get_claimed),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("SetCraftingOrderCrafterProfession", set_profession)
}

fn set_profession(state: &mut LuaState) -> LuaResult<u32> {
    let id = customer_lifecycle::read_order_id(state)?;
    let profession = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let inputs = &mut sim.crafting.reagents;
    if !inputs.orders.contains_key(&id) {
        return Err(runtime_error("unknown crafting order"));
    }
    inputs.crafter_professions.insert(id, profession);
    Ok(0)
}

fn read_request(state: &mut LuaState, request: Val) -> LuaResult<CrafterOrderRequest> {
    let number =
        |state: &mut LuaState, key| crafting_input::integer(table_get(state, request, key), key, 0);
    let ability = match table_get(state, request, "selectedSkillLineAbility") {
        Val::Nil => None,
        value => Some(crafting_input::integer(
            value,
            "selectedSkillLineAbility",
            1,
        )?),
    };
    Ok(CrafterOrderRequest {
        profession: number(state, "profession")?,
        ability,
        search_favorites: table_get(state, request, "searchFavorites") == Val::Bool(true),
        kind: number(state, "orderType")?,
        sort: customer_lifecycle::sorts(state, request),
    })
}

fn request_orders(state: &mut LuaState) -> LuaResult<u32> {
    let request = stack_val(state, 1);
    let query = read_request(state, request)?;
    let offset = crafting_input::integer(table_get(state, request, "offset"), "offset", 0)?;
    borrow_state_mut(state)?.crafting.reagents.crafter_request = Some(query);
    customer_lifecycle::invoke_request(
        state,
        request,
        &[
            Val::Num(f64::from(OK)),
            Val::Num(f64::from(query.kind)),
            Val::Bool(false),
            Val::Bool(false),
            Val::Num(f64::from(offset)),
            Val::Bool(true),
        ],
    )
}

fn matches_request(
    inputs: &CraftingInputs,
    order: &CraftingOrder,
    request: CrafterOrderRequest,
) -> bool {
    inputs.crafter_professions.get(&order.order_id) == Some(&request.profession)
        && order.request.order_type == request.kind
        && request
            .ability
            .is_none_or(|id| id == order.request.skill_line_ability_id)
        && order.details.order_state == CREATED
}

fn get_orders(state: &mut LuaState) -> LuaResult<u32> {
    let rows = {
        let sim = borrow_state(state)?;
        let inputs = &sim.crafting.reagents;
        let mut rows = Vec::new();
        if let Some(request) = inputs.crafter_request {
            rows.extend(
                inputs
                    .orders
                    .values()
                    .filter(|row| {
                        matches_request(inputs, row, request)
                            && (!request.search_favorites
                                || sim.crafting.recipe_favorites.contains(row.recipe_id))
                    })
                    .cloned(),
            );
            customer_lifecycle::sort_orders(&mut rows, request.sort);
        }
        rows
    };
    let result = crafting_tables::orders(state, &rows);
    state.push(result);
    Ok(1)
}

fn claimed_order(inputs: &CraftingInputs) -> Option<&CraftingOrder> {
    inputs.orders.values().find(|row| {
        inputs.crafter_professions.contains_key(&row.order_id) && row.details.order_state == CLAIMED
    })
}

fn get_claimed(state: &mut LuaState) -> LuaResult<u32> {
    let row = claimed_order(&borrow_state(state)?.crafting.reagents).cloned();
    let result = row
        .as_ref()
        .map_or(Val::Nil, |row| crafting_tables::order(state, row));
    state.push(result);
    Ok(1)
}

#[derive(Clone, Copy)]
struct Transition {
    before: i32,
    after: i32,
    failure: i32,
    event: &'static str,
    requires_fulfillable: bool,
}

const CLAIM: Transition = Transition {
    before: CREATED,
    after: CLAIMED,
    failure: 6,
    event: "CRAFTINGORDERS_CLAIM_ORDER_RESPONSE",
    requires_fulfillable: false,
};
const RELEASE: Transition = Transition {
    before: CLAIMED,
    after: CREATED,
    failure: 13,
    event: "CRAFTINGORDERS_RELEASE_ORDER_RESPONSE",
    requires_fulfillable: false,
};
const REJECT: Transition = Transition {
    before: CREATED,
    after: REJECTED,
    failure: 12,
    event: "CRAFTINGORDERS_REJECT_ORDER_RESPONSE",
    requires_fulfillable: false,
};
const FULFILL: Transition = Transition {
    before: CLAIMED,
    after: FULFILLED,
    failure: 10,
    event: "CRAFTINGORDERS_FULFILL_ORDER_RESPONSE",
    requires_fulfillable: true,
};

fn claim(state: &mut LuaState) -> LuaResult<u32> {
    transition(state, CLAIM, false)
}
fn release(state: &mut LuaState) -> LuaResult<u32> {
    transition(state, RELEASE, false)
}
fn reject(state: &mut LuaState) -> LuaResult<u32> {
    transition(state, REJECT, true)
}
fn fulfill(state: &mut LuaState) -> LuaResult<u32> {
    transition(state, FULFILL, true)
}

fn ineligible_result(inputs: &CraftingInputs, id: u32, change: Transition) -> i32 {
    let own = inputs.orders.contains_key(&id) && !inputs.crafter_professions.contains_key(&id);
    if change.after == CLAIMED && own {
        CANNOT_CLAIM_OWN
    } else {
        change.failure
    }
}

fn apply_transition(
    inputs: &mut CraftingInputs,
    id: u32,
    profession: i32,
    change: Transition,
    note: Option<String>,
) -> i32 {
    if inputs.crafter_professions.get(&id) != Some(&profession) {
        return ineligible_result(inputs, id, change);
    }
    if change.after == CLAIMED && claimed_order(inputs).is_some() {
        return change.failure;
    }
    let Some(row) = inputs.orders.get_mut(&id) else {
        return change.failure;
    };
    if row.details.order_state != change.before
        || (change.requires_fulfillable && !row.details.is_fulfillable)
    {
        return change.failure;
    }
    row.details.order_state = change.after;
    if let Some(note) = note {
        inputs.crafter_notes.insert(id, note);
    }
    OK
}

fn transition(state: &mut LuaState, change: Transition, has_note: bool) -> LuaResult<u32> {
    let id = customer_lifecycle::read_order_id(state)?;
    let note = if has_note {
        Some(String::from_stack(state, 2)?)
    } else {
        None
    };
    let profession = i32::from_stack(state, if has_note { 3 } else { 2 })?;
    let result = apply_transition(
        &mut borrow_state_mut(state)?.crafting.reagents,
        id,
        profession,
        change,
        note,
    );
    let order_id = create_string(state, &id.to_string());
    dispatch_event_now(
        state,
        change.event,
        &[Val::Num(f64::from(result)), order_id],
    )?;
    if result == OK {
        if change.after == CLAIMED {
            dispatch_event_now(state, "CRAFTINGORDERS_CLAIMED_ORDER_ADDED", &[])?;
        } else if change.before == CLAIMED {
            dispatch_event_now(state, "CRAFTINGORDERS_CLAIMED_ORDER_REMOVED", &[])?;
        }
    }
    Ok(0)
}
