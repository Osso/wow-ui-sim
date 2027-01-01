pub use sim_base::c_api::c_spell_maw_powers::MawPowers;
pub(crate) use sim_combat::c_api::c_spell_maw_powers::register;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_combat::c_api::c_spell_maw_powers::register_admin;
