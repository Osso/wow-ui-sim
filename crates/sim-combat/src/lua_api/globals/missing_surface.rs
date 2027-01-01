#[cfg(modern_retail_api)]
pub(super) use sim_base::lua_api::globals::missing_surface::ensure_namespace;
#[cfg(classic_client_api)]
pub(super) use sim_base::lua_api::globals::missing_surface::get_spell_link_global;
pub(super) use sim_base::lua_api::globals::missing_surface::set_table_array;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::missing_surface::strconcat;
pub mod professions;
pub mod tooltip_info;
pub mod traits;
