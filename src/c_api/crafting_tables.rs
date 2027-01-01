#[path = "c_trade_skill_modifications.rs"]
pub(crate) mod trade_skill_modifications;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[path = "c_trade_skill_operations.rs"]
pub mod trade_skill_operations;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[path = "c_trade_skill_submissions.rs"]
pub mod trade_skill_submissions;
#[path = "c_trade_skill_targeting.rs"]
pub mod trade_skill_targeting;
