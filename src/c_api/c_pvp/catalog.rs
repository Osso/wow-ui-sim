//! Explicit PvP catalog/eligibility snapshots; queue requests use the existing queue.
pub use super::skirmish::SkirmishInfo;
pub use sim_base::c_api::c_pvp::catalog::BattlegroundInfo;
pub use sim_base::c_api::c_pvp::catalog::HonorRewardInfo;
pub use sim_base::c_api::c_pvp::catalog::PvpCatalog;
pub(crate) use sim_social::c_api::c_pvp::catalog::register_admin;
