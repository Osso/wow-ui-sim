//! INFERRED: current house-chest capacity and exemption totals are a host snapshot.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

#[derive(Clone, Debug, Default)]
pub(super) struct StorageCounts {
    pub(super) total: u32,
    pub(super) exempt: u32,
    pub(super) maximum: u32,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingStorageCounts", set_counts)
}

fn set_counts(state: &mut LuaState) -> LuaResult<u32> {
    let counts = StorageCounts {
        total: u32::from_stack(state, 1)?,
        exempt: u32::from_stack(state, 2)?,
        maximum: u32::from_stack(state, 3)?,
    };
    if counts.exempt > counts.total {
        return Err(runtime_error("exempt storage count exceeds total"));
    }
    borrow_state_mut(state)?.housing.catalog.storage_counts = counts;
    Ok(0)
}
