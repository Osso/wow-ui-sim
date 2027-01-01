#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::lua_api::talent_state::FIRST_ACTIVE_CONFIG;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::lua_api::talent_state::NAMED_LOADOUTS;
#[cfg(any(
    all(
        any(feature = "retail-12-1-5", feature = "client-wowforever"),
        modern_retail_api
    ),
    feature = "client-wowforever",
    feature = "retail-12-1-5"
))]
pub use sim_base::lua_api::talent_state::TalentLoadoutState;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "client-wowforever",
    modern_retail_api
))]
pub use sim_base::lua_api::talent_state::TalentState;
pub(crate) use sim_base::lua_api::talent_state::seeded_config_spec_id;
#[cfg(any(any(modern_retail_api, feature = "client-mists"), modern_retail_api))]
pub(crate) use sim_base::lua_api::talent_state::seeded_loadout_ids;
pub(crate) use sim_base::lua_api::talent_state::tally_currency_spent;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn highest_seeded_config_id() -> i32 {
    let specs = crate::specializations::SPECS.iter();
    let active = specs.map(|spec| FIRST_ACTIVE_CONFIG + spec.id as i32);
    let named = NAMED_LOADOUTS.iter().map(|row| row.0);
    active.chain(named).fold(0, i32::max)
}
