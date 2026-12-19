//! Host-supplied raid-list support and availability for Forever Social UI.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

#[derive(Default, PartialEq)]
pub(crate) struct RaidListStatus {
    supported: bool,
    enabled: bool,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Forever PartyInfoSystemStatusDocumentation.lua:11,20.
    table_set_rust_fn_static(state, ns, "IsRaidListSupported", raid_list_supported)?;
    table_set_rust_fn_static(state, ns, "IsRaidListEnabled", raid_list_enabled)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRaidListStatus", supply_raid_list_status)
}

fn raid_list_supported(state: &mut LuaState) -> LuaResult<u32> {
    let supported = borrow_state(state)?.raid_list_status.supported;
    state.push(Val::Bool(supported));
    Ok(1)
}

fn raid_list_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.raid_list_status.enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_raid_list_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = RaidListStatus {
        supported: bool::from_stack(state, 1)?,
        enabled: bool::from_stack(state, 2)?,
    };
    let mut sim = borrow_state_mut(state)?;
    if sim.raid_list_status == status {
        return Ok(0);
    }
    sim.raid_list_status = status;
    drop(sim);
    dispatch_event_now(state, "SOCIAL_UI_RAID_LIST_SYSTEM_STATUS_UPDATED", &[])?;
    Ok(0)
}
