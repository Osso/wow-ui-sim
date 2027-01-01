//! Host-backed initiative records, neighborhood selection, request replies,
//! tracked task membership and reward scales.

pub(super) use sim_housing::c_api::c_neighborhood_initiative::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod admin;
pub mod model;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use admin::register_admin;
