pub use crate::lua_api::state_types::data::pvp_fields::OutdoorPvpWorldState;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_social::c_api::c_pvp::outdoor_wait_state::can_queue_for_wintergrasp;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_social::c_api::c_pvp::outdoor_wait_state::get_wintergrasp_wait_time;
