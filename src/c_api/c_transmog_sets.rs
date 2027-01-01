pub(super) use sim_housing::c_api::c_transmog_sets::register;
pub(crate) use sim_housing::c_api::c_transmog_sets::register_admin;
mod catalog;
pub use catalog::{
    TransmogSetInfo, TransmogSetItemInfo, TransmogSetPrimaryAppearanceInfo, TransmogSets,
};
