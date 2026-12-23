//! Wrath `Blizzard_BarberShopUI.lua` globals over the barber-chair style rings.
use crate::c_api::c_barber_shop::classic_style;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// INFERRED: the native price depends on level and client data; charge one gold for
/// each changed attribute.
const COPPER_PER_CHANGE: i64 = 10_000;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    for (name, function) in [
        (
            "GetHairCustomization",
            customization_token as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetFacialHairCustomization", customization_token),
        ("CanAlterSkin", can_alter_skin),
        ("GetBarberShopStyleInfo", style_info),
        ("SetNextBarberShopStyle", set_next_style),
        ("GetBarberShopTotalCost", total_cost),
        ("ApplyBarberShopStyle", apply),
        ("BarberShopReset", reset),
        ("CancelBarberShop", cancel),
    ] {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

/// Token of the `HAIR_%s_STYLE` and `FACIAL_HAIR_%s` labels. Race variants such as
/// Tauren horns are not modeled.
fn customization_token(state: &mut LuaState) -> LuaResult<u32> {
    let token = create_string(state, "NORMAL");
    state.push(token);
    Ok(1)
}

/// Only Tauren alter their skin, and that ring is not modeled.
fn can_alter_skin(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// Style ring of a one-based selector ID.
fn selector_ring(state: &LuaState) -> LuaResult<usize> {
    let selector = i32::from_stack(state, 1)?;
    Ok(usize::try_from(selector - 1).unwrap_or(usize::MAX))
}

/// `name, _, _, isCurrent` for selector 1..3; selector 4 has no style.
fn style_info(state: &mut LuaState) -> LuaResult<u32> {
    let ring = selector_ring(state)?;
    let style = classic_style(state, ring)?;
    let (name, changed) = match style {
        Some((_, name, changed)) => (create_string(state, &name), changed),
        None => (Val::Nil, false),
    };
    state.push(name);
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Bool(!changed));
    Ok(4)
}

/// The "previous" arrow passes a second argument.
fn set_next_style(state: &mut LuaState) -> LuaResult<u32> {
    let ring = selector_ring(state)?;
    let backward = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    borrow_state_mut(state)?
        .barber_shop
        .cycle_style(ring, backward);
    Ok(0)
}

fn cost_of(host: &SimState) -> i64 {
    i64::from(host.barber_shop.changed_styles()) * COPPER_PER_CHANGE
}

fn total_cost(state: &mut LuaState) -> LuaResult<u32> {
    let cost = cost_of(&*borrow_state(state)?);
    state.push(Val::Num(cost as f64));
    Ok(1)
}

/// Pay for and wear the previewed styles; nothing happens without the money.
fn apply(state: &mut LuaState) -> LuaResult<u32> {
    let bought = {
        let mut host = borrow_state_mut(state)?;
        let cost = cost_of(&host);
        let affordable = cost > 0 && host.player.money >= cost;
        if affordable {
            host.player.money -= cost;
            host.barber_shop.keep_styles();
        }
        affordable
    };
    if bought {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "BARBER_SHOP_SUCCESS", &[])?;
        dispatch_event_now(state, "BARBER_SHOP_APPEARANCE_APPLIED", &[])?;
    }
    Ok(0)
}

fn reset(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.barber_shop.discard_styles();
    Ok(0)
}

fn cancel(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.barber_shop.discard_styles();
    dispatch_event_now(state, "BARBER_SHOP_CLOSE", &[])?;
    Ok(0)
}
