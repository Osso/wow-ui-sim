//! Opening of a catalog shop interaction, evidence: clean-room answer 568.
//!
//! VERIFIED: each open makes a new session identifier, examines neither the shop, the player nor
//! a house, and sends `SHOW_NEW_PRODUCT_NOTIFICATION` before it returns the identifier.
use crate::c_api::helpers::ensure_namespace;
use crate::event::{Event, EventArg};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(feature = "client-ptr")]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::hash::{BuildHasher, RandomState};

/// The native source of an interaction.
#[derive(Clone, Copy)]
enum Source {
    House = 1,
    Shop = 2,
    /// `ValidateOverrideShopInteraction` accepts only this source.
    #[cfg(feature = "client-ptr")]
    Rewards = 3,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_CatalogShop")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "OpenCatalogShopInteractionFromHouse",
        open_from_house,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "OpenCatalogShopInteractionFromShop",
        open_from_shop,
    )?;
    #[cfg(feature = "client-ptr")]
    table_set_rust_fn_static(
        state,
        namespace,
        "OpenCatalogShopInteractionFromRewards",
        open_from_rewards,
    )?;
    table_set_rust_fn_static(state, namespace, "CloseCatalogShopInteraction", close)
}

fn open_from_house(state: &mut LuaState) -> LuaResult<u32> {
    open(state, Source::House)
}

fn open_from_shop(state: &mut LuaState) -> LuaResult<u32> {
    open(state, Source::Shop)
}

#[cfg(feature = "client-ptr")]
fn open_from_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let is_enabled =
        crate::c_api::ptr_i4_game_rules::rewards_shop_mirror(&borrow_state(state)?.cvars)?;
    if is_enabled {
        return open(state, Source::Rewards);
    }
    // VERIFIED (answer 646): without the rewards shop the call closes the interaction.
    forget_interaction(state)?;
    let no_session = create_string(state, "");
    state.push(no_session);
    Ok(1)
}

fn open(state: &mut LuaState, source: Source) -> LuaResult<u32> {
    let session = new_session();
    record_interaction(state, source, &session)?;
    dispatch_event_now(state, "SHOW_NEW_PRODUCT_NOTIFICATION", &[])?;
    request_catalog(state, &session)?;
    let session = create_string(state, &session);
    state.push(session);
    Ok(1)
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    forget_interaction(state)?;
    Ok(0)
}

#[cfg(feature = "client-ptr")]
fn forget_interaction(state: &LuaState) -> LuaResult<()> {
    borrow_state_mut(state)?.catalog_shop_interaction = Default::default();
    Ok(())
}

#[cfg(not(feature = "client-ptr"))]
fn forget_interaction(_: &LuaState) -> LuaResult<()> {
    Ok(())
}

/// Random lowercase hexadecimal digits in the groups 8-4-4-4-12.
fn new_session() -> String {
    let random = || RandomState::new().hash_one(());
    let digits = format!("{:016x}{:016x}", random(), random());
    [0..8, 8..12, 12..16, 16..20, 20..32]
        .map(|group| &digits[group])
        .join("-")
}

/// Only PTR can ask for the open interaction.
#[cfg(feature = "client-ptr")]
fn record_interaction(state: &LuaState, source: Source, session: &str) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    sim.catalog_shop_interaction.mode = source as i32;
    sim.catalog_shop_interaction.session = session.as_bytes().to_vec();
    Ok(())
}

#[cfg(not(feature = "client-ptr"))]
fn record_interaction(_: &LuaState, _: Source, _: &str) -> LuaResult<()> {
    Ok(())
}

/// INFERRED: the shop answers after the call, first with the products. VERIFIED: the stock shop
/// ignores an answer for another session than the one that this call returned.
fn request_catalog(state: &LuaState, session: &str) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    for name in ["CATALOG_SHOP_DATA_REFRESH", "CATALOG_SHOP_FETCH_SUCCESS"] {
        sim.events.push(Event {
            name: name.to_string(),
            args: vec![EventArg::String(session.to_string())],
        });
    }
    Ok(())
}
