pub use crate::lua_api::state_types::data::pvp_fields::BattlefieldVehicle;
#[cfg(any(modern_retail_api, feature = "client-wrath"))]
#[cfg(feature = "client-wrath")]
pub(crate) use sim_social::c_api::c_pvp::battlefield_vehicles::map_icon_scale;
