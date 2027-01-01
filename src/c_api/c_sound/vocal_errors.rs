use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_system::c_api::c_sound::vocal_errors::play_error;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    crate::c_api::register_namespace_function_from_r88y(
        state,
        "C_Sound",
        "PlayVocalErrorSound",
        play_error,
    )
}
