#[cfg(feature = "retail-12-1-5")]
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_system::c_api::scenario_observations::advancement_readings::register_azeriteessence;
use sim_system::c_api::scenario_observations::advancement_readings::register_garrison;
use sim_system::c_api::scenario_observations::advancement_readings::register_mythicplus;
use sim_system::c_api::scenario_observations::advancement_readings::register_soulbinds;
use sim_system::c_api::scenario_observations::advancement_readings::register_tradeskillui;
use sim_system::c_api::scenario_observations::advancement_readings::register_traits;
use sim_system::c_api::scenario_observations::advancement_readings::register_transmogcollection;
pub(super) use sim_system::c_api::scenario_observations::advancement_readings::supply;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_azeriteessence(state)?;
    register_tradeskillui(state)?;
    register_traits(state)?;
    register_soulbinds(state)?;
    register_garrison(state)?;
    register_mythicplus(state)?;
    register_transmogcollection(state)?;
    super::trait_operations::register(state)
}

#[cfg(feature = "retail-12-1-5")]
pub(super) fn register_inspect_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function(
        "SetValidInspectTalentData",
        crate::c_api::inspect_talents::supply,
    )
}
