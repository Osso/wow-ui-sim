pub mod legacy_globals;
#[cfg(feature = "retail-12-1-5")]
#[cfg(any(modern_retail_api, classic_client_api))]
pub(crate) use legacy_globals::legacy_quest_green_range;
