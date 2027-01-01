pub(crate) use sim_combat::c_api::target_spell::register;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_combat::c_api::target_spell::register_admin;
