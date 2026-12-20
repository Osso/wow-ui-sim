//! Keep outbound settings requests separate from the observed access mask.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseSettingsRequest {
    pub cosmetic_owner_guid: String,
    pub access_flags: u32,
}

#[derive(Clone, Debug, Default)]
pub struct HouseSettingsState {
    // Clean-room 2026-12-20 item 16: starts at zero. No inbound commit is modeled.
    access_flags: u32,
    pub outbound_requests: Vec<HouseSettingsRequest>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_Housing")?;
    table_set_rust_fn_static(state, ns, "GetHousingAccessFlags", access_flags)?;
    table_set_rust_fn_static(state, ns, "SaveHouseSettings", save_house_settings)
}

fn access_flags(state: &mut LuaState) -> LuaResult<u32> {
    let flags = borrow_state(state)?.housing.settings.access_flags;
    state.push(Val::Num(f64::from(flags)));
    Ok(1)
}

fn save_house_settings(state: &mut LuaState) -> LuaResult<u32> {
    let cosmetic_owner_guid = String::from_stack(state, 1)?;
    let access_flags = u32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .housing
        .settings
        .outbound_requests
        .push(HouseSettingsRequest {
            cosmetic_owner_guid,
            access_flags,
        });
    Ok(0)
}
