#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod progress;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use progress::ActivityTierProgress;
pub mod vault;
