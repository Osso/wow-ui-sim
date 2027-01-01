#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_housing::c_api::journal_collected::register_dragonriding_admin;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_housing::c_api::journal_collected::register_dragonriding_mounts;
pub(crate) use sim_housing::c_api::journal_collected::register_has_any_toy;
pub(crate) use sim_housing::c_api::journal_collected::register_has_displayable_mount;
