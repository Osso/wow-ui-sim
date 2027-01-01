//! Host-seeded quest favor inputs for Retail 12.0.5 row 293 and per-quest short
//! expiration warning flags (Retail 12.0.7 and Forever).
//! INFERRED context selection, false default clamp, strict u32 IDs, zero on a miss
//! and public outputs; cached declarations alone do not establish native parity.

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod favor;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-5"))]
pub use favor::QuestFavorState;
