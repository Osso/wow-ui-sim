use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_system::c_api::c_frame_manager::query_visibility;
pub(crate) use sim_system::c_api::c_frame_manager::register_admin;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let publish = if crate::client_profile::registers_retail_12_1_models() {
        super::register_namespace_function_from_r88y
    } else {
        super::register_unknown_namespace_function
    };
    publish(
        state,
        "C_FrameManager",
        "GetFrameVisibilityState",
        query_visibility,
    )
}
