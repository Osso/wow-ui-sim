use super::*;
use sim_combat::lua_api::globals::missing_surface::traits::c_traits::registration::register_c_traits_query_fns;
use sim_combat::lua_api::globals::missing_surface::traits::c_traits::registration::register_c_traits_rank_action_fns;
use sim_combat::lua_api::globals::missing_surface::traits::c_traits::registration::register_c_traits_staged_action_fns;
use sim_combat::lua_api::globals::missing_surface::traits::c_traits::registration::register_c_traits_system_action_fns;

fn register_c_traits_action_fns(state: &mut LuaState, table_ref: LuaTableRef) -> LuaResult<()> {
    register_c_traits_system_action_fns(state, table_ref)?;
    register_c_traits_staged_action_fns(state, table_ref)?;
    #[cfg(modern_retail_api)]
    crate::c_api::profession_spec_inputs::staging::register(state, table_ref)?;
    register_c_traits_rank_action_fns(state, table_ref)?;
    Ok(())
}

pub(super) fn register_c_traits(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Traits")?;
    register_c_traits_query_fns(state, table_ref)?;
    register_c_traits_action_fns(state, table_ref)?;
    Ok(())
}
