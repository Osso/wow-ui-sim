pub(crate) use retail::register_all;
pub use sim_base::lua_api::globals::real::publication_12_0_0::PlainGlobalInputs;
pub use sim_base::lua_api::globals::real::publication_12_0_0::ThreatLeadSnapshot;
pub(crate) use sim_system::lua_api::globals::real::publication_12_0_0::admin_set_active_raid_markers;
pub(crate) use sim_system::lua_api::globals::real::publication_12_0_0::register_raid_marker_capability;
pub(crate) use sim_system::lua_api::globals::real::publication_12_0_0::register_world_marker_state;

mod retail {
    pub(crate) use sim_system::lua_api::globals::real::publication_12_0_0::retail::register_all;
}
