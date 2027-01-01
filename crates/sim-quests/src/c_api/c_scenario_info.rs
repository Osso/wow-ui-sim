//! Modeled unit criteria input for `C_ScenarioInfo`.

#[cfg(any(modern_retail_api, classic_client_api))]
pub use sim_base::c_api::c_scenario_info::UnitCriteriaProgress;
#[cfg(any(modern_retail_api, classic_client_api))]
mod current;
pub(crate) mod information;
#[cfg(scenario_api)]
mod map_icons;
#[cfg(scenario_api)]
mod proving_grounds;
#[cfg(scenario_api)]
mod scenario;

/// Wrath has none of these. Era and Anniversary have no scenario trackers, only the queries of `current`.
#[cfg(any(modern_retail_api, classic_client_api))]
pub fn register(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    #[cfg(scenario_api)]
    {
        map_icons::register(state)?;
        proving_grounds::register(state)?;
        scenario::register(state)?;
    }
    current::register(state)
}
