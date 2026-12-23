//! `C_BarberShop` members of the Classic `Blizzard_BarberShopUI.lua`: one style ring
//! per `Enum.CharCustomizationType`.
use super::classic_style;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// `Enum.CharCustomizationType.Hair`, the first type with a modeled ring. Hair color
/// and facial hair follow it.
const FIRST_RING_TYPE: i32 = 2;

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "IsValidCustomizationType",
            is_valid_type as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetCustomizationTypeInfo", type_info),
        ("CycleCharCustomization", cycle),
        ("IsViewingNativeSex", is_viewing_native_sex),
        ("IsViewingVisibleSex", is_viewing_visible_sex),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn ring_of(state: &LuaState) -> LuaResult<Option<usize>> {
    let kind = i32::from_stack(state, 1)?;
    Ok(usize::try_from(kind - FIRST_RING_TYPE)
        .ok()
        .filter(|ring| *ring < 3))
}

fn is_valid_type(state: &mut LuaState) -> LuaResult<u32> {
    let valid = ring_of(state)?.is_some();
    state.push(Val::Bool(valid));
    Ok(1)
}

/// `customizationName, name, isCurrent`. INFERRED from `BarberShop_UpdateCost`, which
/// enables Accept when the third value is true: it marks a changed style.
fn type_info(state: &mut LuaState) -> LuaResult<u32> {
    let style = match ring_of(state)? {
        Some(ring) => classic_style(state, ring)?,
        None => None,
    };
    let (label, name, changed) = style.unwrap_or_default();
    let label = create_string(state, &label);
    state.push(label);
    let name = create_string(state, &name);
    state.push(name);
    state.push(Val::Bool(changed));
    Ok(3)
}

/// The panel passes `true` from its "previous" arrow.
fn cycle(state: &mut LuaState) -> LuaResult<u32> {
    let backward = bool::from_stack(state, 2)?;
    if let Some(ring) = ring_of(state)? {
        borrow_state_mut(state)?
            .barber_shop
            .cycle_style(ring, backward);
        dispatch_event_now(state, "BARBER_SHOP_CAMERA_VALUES_UPDATED", &[])?;
    }
    Ok(0)
}

fn is_viewing_native_sex(state: &mut LuaState) -> LuaResult<u32> {
    let native = {
        let host = borrow_state(state)?;
        let worn = host.player.sex - 2;
        host.barber_shop.selected_sex.is_none_or(|sex| sex == worn)
    };
    state.push(Val::Bool(native));
    Ok(1)
}

fn is_viewing_visible_sex(state: &mut LuaState) -> LuaResult<u32> {
    let sex = i32::from_stack(state, 1)?;
    let visible = {
        let host = borrow_state(state)?;
        host.barber_shop.selected_sex.unwrap_or(host.player.sex - 2)
    };
    state.push(Val::Bool(sex == visible));
    Ok(1)
}
