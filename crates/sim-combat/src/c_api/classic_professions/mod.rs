#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub use crate::c_api::profession_catalog as catalog;
