use super::ensure_namespace;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::missing_surface::traits::player_spec_id;
use sim_combat::lua_api::globals::missing_surface::traits::LuaTableRef;

pub(crate) mod c_traits;
#[cfg(modern_retail_api)]
mod class_talents;
pub(crate) mod purchase;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod refund_all;

pub(super) fn register_trait_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_traits::register_c_traits(state)?;
    #[cfg(modern_retail_api)]
    class_talents::register_c_class_talents(state)?;
    Ok(())
}
