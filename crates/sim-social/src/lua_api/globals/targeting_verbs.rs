pub(crate) use sim_base::lua_api::globals::targeting_verbs::keep_selected_members;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_base::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::lua_api::globals::targeting_verbs::target_snapshot_for_guid;
