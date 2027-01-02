use super::create_frame_from_args;
use super::template_scope::{requested_scope, tainted_refusal};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_frames::lua_api::globals::create_frame::options::FUNCTION;
use sim_frames::lua_api::globals::create_frame::options::decode_options;

pub(super) fn create_frame_with_options(state: &mut LuaState) -> LuaResult<u32> {
    let options = stack_val(state, 1);
    if !matches!(options, Val::Table(_)) {
        return Err(runtime_error(
            "CreateFrameWithOptions: options must be a table",
        ));
    }
    let mut args = decode_options(state, options)?;
    // The first line is VERIFIED on Retail, INFERRED on PTR and Forever (item 79). The taint line
    // is INFERRED (request 436).
    if args.forbidden && !rilua::api::state_is_secure(state) {
        return Err(tainted_refusal(state, FUNCTION));
    }
    args.template_scope = requested_scope(state, FUNCTION, &mut args.inherits)?;
    create_frame_from_args(state, args)
}
