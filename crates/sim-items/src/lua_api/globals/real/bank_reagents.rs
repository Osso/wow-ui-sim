use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        lua.state_mut()
            .register_function("ReagentsFromBankAllowed", query)?;
    }
    Ok(())
}

pub fn query(state: &mut LuaState) -> LuaResult<u32> {
    let rule_key = crate::c_api::c_game_rules::key_from_name(state, "CraftFromBankRestricted");
    let allowed = {
        let sim = borrow_state(state)?;
        sim_base::lua_api::globals::real::bank_reagents::are_allowed(
            &sim,
            sim.game_rules.rule_is_active(&rule_key),
        )
    };
    publish_unknown_native_policy(state, allowed)
}

/// UNKNOWN native secret/publication policy. EMULATED ordinary Boolean using
/// current execution provenance; no forced secret marker or taint reset.
fn publish_unknown_native_policy(state: &mut LuaState, allowed: bool) -> LuaResult<u32> {
    state.push(Val::Bool(allowed));
    Ok(1)
}
