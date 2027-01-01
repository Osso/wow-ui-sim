//! Host-supplied content-tracking lists and Retail/Forever queries.
//!
//! Empty lists mean that the simulator host supplied no tracked IDs; they do not
//! establish the native client's initial tracking state.

pub mod actions;
pub mod catalog;

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct ContentTrackingState {
    /// INFERRED (R88cw): collectable-source tracking is disabled until supplied.
    pub collectable_source_tracking_enabled: bool,
    /// Parsed tracking type to ordered ID list. The vector preserves duplicates.
    pub tracked_ids_by_type: BTreeMap<u32, Vec<i32>>,
    pub catalog: catalog::TrackingCatalog,
}

/// The shipped Retail and PTR scenario owns the initial set of trackables. This is
/// authored scenario eligibility, not a native server rule.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn seed_scenario_achievement_catalog(sim: &mut crate::lua_api::state::SimState) {
    let catalog = &mut sim.content_tracking.catalog.trackables;
    for info in sim.achievements.values() {
        if info.is_statistic
            || info.is_guild
            || sim.world.earned_achievements.contains(&info.achievement_id)
        {
            continue;
        }
        let row = catalog::Trackable::scenario_achievement(info);
        if !catalog.iter().any(|existing| existing.key() == row.key()) {
            catalog.push(row);
        }
    }
}
