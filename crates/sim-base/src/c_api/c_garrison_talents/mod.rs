pub mod model;

#[cfg(feature = "client-wowforever")]
#[cfg(modern_retail_api)]
pub(crate) use model::Catalog;
#[cfg(modern_retail_api)]
pub(crate) use model::ProgressSnapshot;
