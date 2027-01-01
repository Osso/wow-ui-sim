use crate::lua_bridge::stack_val;
use rilua::LuaError;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::coerce_number;
pub(super) use sim_base::lua_api::globals::real::stdlib_arguments::optional_int32;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::required_text;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::table_argument;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::text_argument;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::usage_error;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::usage_integer;

pub(super) fn detailed_usage_error(
    state: &LuaState,
    index: i32,
    detail: &str,
    usage: &str,
) -> LuaError {
    if stack_val(state, index).is_nil() {
        return usage_error(state, index, usage);
    }
    usage_error(state, index, &format!("{detail} - {usage}"))
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn optional_string_bytes(state: &LuaState, index: i32) -> Option<&[u8]> {
    let Val::Str(reference) = stack_val(state, index) else {
        return None;
    };
    state
        .gc
        .string_arena
        .get(reference)
        .map(|string| string.data())
}
