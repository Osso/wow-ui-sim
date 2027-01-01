//! State-backed stable APIs; Camelot read data is isolated from other profiles.

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) use sim_base::c_api::c_stable_info::close_pet_stables;
pub mod active_list;
#[cfg(feature = "retail-12-1-5")]
mod commands;
#[cfg(feature = "retail-12-1-5")]
mod diet;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    classic_client_api
))]
pub mod food_catalog;
#[cfg(modern_retail_api)]
pub mod forever;
pub mod pet_info;
pub mod pet_spec_infos;

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn register_c_stable_info_surface(state: &mut LuaState) -> LuaResult<()> {
    // Retail 12 products publish the whole Forever-declared surface first. The modeled
    // Retail/PTR modules register afterwards and own every function they implement.
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        forever::register(state)?;
    }
    active_list::register(state)?;
    pet_info::register(state)?;
    pet_spec_infos::register(state)?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_commands(state)?;
    register_stable_core(state)
}

#[cfg(feature = "retail-12-1-5")]
fn register_retail_commands(state: &mut LuaState) -> LuaResult<()> {
    commands::register(state)?;
    diet::register(state)
}

fn register_stable_core(state: &mut LuaState) -> LuaResult<()> {
    let stable_info = ensure_namespace(state, "C_StableInfo")?;
    table_set_rust_fn_static(
        state,
        stable_info,
        "IsAtPetStable",
        c_stable_info_is_at_pet_stable,
    )?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    table_set_rust_fn_static(state, stable_info, "ClosePetStables", close_pet_stables)?;
    #[cfg(feature = "rest-policy-flags")]
    table_set_rust_fn_static(state, stable_info, "IsBonusPetSlotAvailable", |s| {
        let available = borrow_state(s)?.pet_bonus_slot_available;
        s.push(Val::Bool(available));
        Ok(1)
    })?;
    Ok(())
}

fn c_stable_info_is_at_pet_stable(state: &mut LuaState) -> LuaResult<u32> {
    let open = borrow_state(state)?.pet_stables_open;
    state.push(Val::Bool(open));
    Ok(1)
}
