//! Modeled unit criteria input for `C_ScenarioInfo`.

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
pub(super) fn register(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    #[cfg(scenario_api)]
    {
        map_icons::register(state)?;
        proving_grounds::register(state)?;
        scenario::register(state)?;
    }
    current::register(state)
}

/// Supplied M+ Enemy Forces credit; percent and display text are not derived.
#[derive(Debug, Clone)]
pub struct UnitCriteriaProgress {
    pub actual_value: i32,
    pub percent_value: f64,
    pub percent_value_string: String,
    /// Inferred input-boundary classification, not a token-name heuristic.
    /// Replace with modeled identity restriction once native evidence exists.
    pub identity_restricted: bool,
}
