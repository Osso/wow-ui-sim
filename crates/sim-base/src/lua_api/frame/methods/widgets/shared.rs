//! Helpers shared across all widget method submodules.

use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn val_to_f64(val: Val) -> f64 {
    match val {
        Val::Num(n) => n,
        _ => 0.0,
    }
}

/// Native setters read a flag by its Lua truth: `0` and `""` are true (clean-room answers 356 and 450).
pub fn val_to_bool(val: Val) -> bool {
    val.is_truthy()
}

pub fn opt_string(state: &LuaState, index: i32) -> Option<String> {
    val_to_string(state, stack_val(state, index))
}

/// An argument that is absent or nil is false.
pub fn bool_arg(state: &LuaState, index: i32) -> bool {
    val_to_bool(stack_val(state, index))
}

pub fn opt_f32(state: &LuaState, index: i32) -> Option<f32> {
    crate::lua_api::frame::methods::methods_helpers::numeric_f32(state, stack_val(state, index))
}
