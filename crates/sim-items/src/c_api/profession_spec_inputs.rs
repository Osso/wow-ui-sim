#[cfg(modern_retail_api)]
pub use sim_base::c_api::profession_spec_inputs::ProfessionSpecInputs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::profession_spec_inputs::ProfessionSpecSkillLine;
pub use sim_base::c_api::profession_spec_inputs::ProfessionSpecTabInfo;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::profession_spec_inputs::ProfessionSpecializationCurrencyInfo;
pub use sim_base::c_api::profession_spec_inputs::ProfessionSpecializationTabInfo;
pub use sim_base::c_api::profession_spec_inputs::SkillRank;
pub mod staging;
