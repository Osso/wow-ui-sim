#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod brawl_info;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use brawl_info::PvpBrawlInfo;
