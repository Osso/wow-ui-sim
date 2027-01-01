pub use crate::lua_api::state_types::data::transmog_collection_types::AppearanceSourceInfo;
#[cfg(all(
    any(feature = "retail-12-0-5", feature = "client-wowforever"),
    feature = "retail-12-0-5"
))]
pub(crate) use sim_housing::c_api::c_transmog_collection::appearance_source_info::read_source_info;
