//! R44-Q18: server-supplied Glue feature status, independent of realm/character.

use crate::lua_api::WowLuaEnv;
pub use sim_base::lua_api::globals::real::glue_feature_status::GlueFeatureStatus;
pub(crate) use sim_combat::lua_api::globals::real::glue_feature_status::register_all;

/// Deliver the host record with the two no-payload notifications in R44 order.
/// This host action dispatches synchronously; native callback latency is not
/// asserted by the model or tests.
pub fn deliver_status(env: &WowLuaEnv, status: GlueFeatureStatus) -> crate::Result<()> {
    env.fire_event("TIMERUNNING_SEASON_UPDATE")?;
    env.state().borrow_mut().glue_feature_status = status;
    #[cfg(feature = "client-wowforever")]
    crate::lua_api::globals::real::name_reservation::set_feature_status(
        env,
        u8::from(status.name_reservation_only),
    );
    env.fire_event("AVAILABLE_GAME_MODES_UPDATED")
}
