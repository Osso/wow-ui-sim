use super::*;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::lua_api::globals::missing_surface::traits::c_traits::change_trait_nodes;
mod registration;

pub(super) fn register_c_traits(state: &mut LuaState) -> LuaResult<()> {
    registration::register_c_traits(state)
}
