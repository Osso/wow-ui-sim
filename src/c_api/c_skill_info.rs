pub use sim_base::c_api::c_skill_info::SkillInfoState;
pub use sim_base::c_api::c_skill_info::SkillLine;
pub(crate) use sim_system::c_api::c_skill_info::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_system::c_api::c_skill_info::register_admin;
