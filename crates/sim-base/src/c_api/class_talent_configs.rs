#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod retail;
#[cfg(modern_retail_api)]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use retail::SavedLoadouts;
