use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::cooldown_duration::global_cooldown_of;
pub(crate) use sim_base::c_api::cooldown_duration::running_spell_cooldown;
pub(crate) use sim_base::c_api::cooldown_duration::select_cooldown_duration_times;

#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
pub(crate) fn read_ignore_gcd(state: &LuaState, index: i32) -> bool {
    cfg!(spell_display_api) && matches!(stack_val(state, index), Val::Bool(true))
}

/// Action/book flags use the cached AllowedWhenUntainted argument policy.
pub(crate) fn read_untainted_ignore_gcd(state: &LuaState, index: i32) -> rilua::LuaResult<bool> {
    if !cfg!(spell_display_api) {
        return Ok(false);
    }
    let input = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    // Inferred compatibility: retain the existing true-only rule for public values.
    Ok(matches!(input, Val::Bool(true)))
}
