pub use sim_base::c_api::c_housing::catalog::HousingCatalogCategoryRecord;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryID;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryPresentation;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryRecord;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryVariantID;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogState;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogSubcategoryRecord;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogVariantRecord;
pub use sim_base::c_api::c_housing::catalog::HousingDecorDyeSlot;
mod decor_identity;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod limits;
#[cfg(modern_retail_api)]
pub mod market_inputs;
#[cfg(modern_retail_api)]
pub(super) mod products;
mod queries;
mod storage;
pub(super) use decor_identity::register as register_decor_identity;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use limits::StorageCounts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use limits::register as register_limits;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use limits::register_admin as register_limits_admin;
pub(super) use queries::register;
pub(crate) use storage::set_variant_stored_count;
