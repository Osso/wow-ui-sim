//! State-backed stable APIs; Camelot read data is isolated from other profiles.

pub(crate) use sim_housing::c_api::c_stable_info::register_c_stable_info_surface;
pub mod active_list;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    classic_client_api
))]
pub(crate) mod food_catalog;
#[cfg(modern_retail_api)]
pub mod forever;
pub mod pet_info;
pub mod pet_spec_infos;
