pub use sim_base::c_api::combat_log_history::CombatLogEntry;
pub use sim_base::c_api::combat_log_history::CombatLogHistory;
pub use sim_base::c_api::combat_log_history::CombatLogMessage;
pub use sim_base::c_api::combat_log_history::CombatLogValue;
pub(crate) use sim_social::c_api::combat_log_history::register;
pub(crate) use sim_social::c_api::combat_log_history::register_admin;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_social::c_api::combat_log_history::register_wrath_globals;
