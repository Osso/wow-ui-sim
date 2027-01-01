use crate::c_api::register_namespace_function_from_r88y;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::c_api::c_wowtoken_secure::retail::MEMBERS;
pub(super) use sim_social::c_api::c_wowtoken_secure::retail::models_member;
use sim_social::c_api::c_wowtoken_secure::retail::publish_legacy_constants;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    publish_legacy_constants(state)?;
    for &(name, function) in MEMBERS {
        register_namespace_function_from_r88y(state, "C_WowTokenSecure", name, function)?;
    }
    Ok(())
}
