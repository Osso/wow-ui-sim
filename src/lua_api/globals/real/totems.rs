pub use sim_base::lua_api::globals::real::totems::Totem;
pub(crate) use sim_combat::lua_api::globals::real::totems::register;
mod lifecycle;
pub(crate) mod multi_cast;
pub(crate) use lifecycle::{admin_set_totem, expire_totems};
