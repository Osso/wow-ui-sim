//! Customer-specific favorite crafting order recipe selection.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) mod customer_browse;

// INFERRED: Retail, PTR and Forever CraftingOrderUIDocumentation.lua:181,214,223,329,428.
// The customer list is independent of crafter favorites (RecipeList.lua:103).
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let orders = super::ensure_namespace(state, "C_CraftingOrders")?;
    for (name, function) in [
        (
            "GetNumFavoriteCustomerOptions",
            count_favorites as rilua::RustFn,
        ),
        ("HasFavoriteCustomerOptions", has_favorites),
        ("IsCustomerOptionFavorited", is_favorite),
        ("SetCustomerOptionFavorited", set_favorite),
    ] {
        table_set_rust_fn_static(state, orders, name, function)?;
    }
    customer_browse::register(state)
}

fn count_favorites(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.crafting.customer_order_favorites.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn has_favorites(state: &mut LuaState) -> LuaResult<u32> {
    let has_favorites = !borrow_state(state)?
        .crafting
        .customer_order_favorites
        .is_empty();
    state.push(Val::Bool(has_favorites));
    Ok(1)
}

fn is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let favorite = borrow_state(state)?
        .crafting
        .customer_order_favorites
        .contains(&recipe_id);
    state.push(Val::Bool(favorite));
    Ok(1)
}

// CraftingOrderUIConstantsDocumentation.lua:36 (all three profiles).
const MAX_FAVORITES: usize = 100;

fn set_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let favorite = bool::from_stack(state, 2)?;
    if recipe_id <= 0 {
        return Ok(0);
    }
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let favorites = &mut sim.crafting.customer_order_favorites;
        if favorite {
            favorites.len() < MAX_FAVORITES && favorites.insert(recipe_id)
        } else {
            favorites.remove(&recipe_id)
        }
    };
    if changed {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "CRAFTINGORDERS_CUSTOMER_FAVORITES_CHANGED",
            &[],
        )?;
    }
    Ok(0)
}
