#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[path = "c_barber_shop/no_client_catalog.rs"]
pub mod client_catalog;
