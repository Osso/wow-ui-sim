pub use sim_base::c_api::forever_talents::ForeverTalentState;
pub use sim_base::c_api::forever_talents::Inspection;
pub use sim_base::c_api::forever_talents::LevelAllowance;
pub use sim_base::c_api::forever_talents::LoadedTraitConfig;
pub use sim_base::c_api::forever_talents::SpellIcons;
pub use sim_base::c_api::forever_talents::TalentGroup;
pub use sim_base::c_api::forever_talents::TalentRow;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::c_api::forever_talents::legacy_tree;
#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub mod catalog;
#[cfg(feature = "client-wowforever")]
pub(crate) mod legacy_reset;
#[cfg(feature = "client-wowforever")]
pub mod specializations;
