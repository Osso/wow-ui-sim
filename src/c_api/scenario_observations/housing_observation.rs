use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_housing::c_api::scenario_observations::housing_observation::register_housingbasicmode;
use sim_housing::c_api::scenario_observations::housing_observation::register_housingcleanupmode;
use sim_housing::c_api::scenario_observations::housing_observation::register_housingcustomizemode;
use sim_housing::c_api::scenario_observations::housing_observation::register_housingexpertmode;
use sim_housing::c_api::scenario_observations::housing_observation::register_housinglayout;
use sim_housing::c_api::scenario_observations::housing_observation::register_housingneighborhood;
pub(super) use sim_housing::c_api::scenario_observations::housing_observation::supply;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_housingbasicmode(state)?;
    register_housingcleanupmode(state)?;
    register_housingcustomizemode(state)?;
    register_housingexpertmode(state)?;
    register_housinglayout(state)?;
    register_housingneighborhood(state)?;
    #[cfg(modern_retail_api)]
    super::bulletin::register(state)?;
    Ok(())
}
