//! Permanent compatibility workarounds for intentionally unsupported UI scope.
//!
//! These are not WoW API implementations. They are explicit simulator
//! compromises kept out of the generic bootstrap/C API surface.

#[cfg(any(modern_retail_api, classic_client_api))]
pub(crate) mod absent_client_services;
#[cfg(classic_client_api)]
pub(crate) mod product_choice;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_absent_services;
