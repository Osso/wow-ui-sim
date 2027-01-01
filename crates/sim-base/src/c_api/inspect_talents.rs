//! Read-only loadouts: the host-supplied one of an inspected unit and the one of `ViewLoadout`.
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::group_queries::existing_unit_level;
use crate::lua_api::globals::unit_misc::unit_token_for_guid;
use crate::lua_api::talent_state::TalentLoadoutState;

// Retail TraitConstantsDocumentation.lua:321.
const INSPECT_CONFIG: i32 = -1;
// Retail ClassTalentImportExport.lua:256 reads and fills it.
#[cfg(modern_retail_api)]
const VIEW_CONFIG: i32 = -3;

pub fn is_inspect_config(config: i32) -> bool {
    ACTIVE.uses_retail_model() && config == INSPECT_CONFIG
}

#[cfg(modern_retail_api)]
pub fn loadout_for_config(
    sim: &crate::lua_api::SimState,
    config: i32,
) -> Option<&TalentLoadoutState> {
    if config == VIEW_CONFIG {
        return Some(&sim.talents.view_loadout);
    }
    is_inspect_config(config).then_some(&sim.scenario_observations.inspect_talent_loadout)
}

#[cfg(not(modern_retail_api))]
pub fn loadout_for_config(
    _sim: &crate::lua_api::SimState,
    _config: i32,
) -> Option<&TalentLoadoutState> {
    None
}

pub fn inspected_spec(sim: &crate::lua_api::SimState) -> Option<u32> {
    sim.inspect_specialization_cache
        .as_ref()
        .map(|(_, spec)| *spec)
}

pub(crate) fn inspected_level(sim: &crate::lua_api::SimState) -> Option<i32> {
    let (guid, _) = sim.inspect_specialization_cache.as_ref()?;
    let unit = unit_token_for_guid(sim, guid)?;
    Some(existing_unit_level(sim, &unit))
}
