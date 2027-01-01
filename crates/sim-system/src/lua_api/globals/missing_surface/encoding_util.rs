use super::ensure_namespace;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::missing_surface::encoding_util::json_to_lua_value;
pub(crate) use sim_base::lua_api::globals::missing_surface::encoding_util::lua_value_to_json;

pub fn register_encoding_util_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_EncodingUtil")?;
    let methods: &[(&'static str, RustFn)] = &[
        ("SerializeJSON", encoding_util_serialize_json),
        ("DeserializeJSON", encoding_util_deserialize_json),
    ];
    for &(name, func) in methods {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

fn encoding_util_serialize_json(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let Some(json) = lua_value_to_json(state, value) else {
        return Ok(0);
    };
    let text = create_string(state, &json.to_string());
    state.push(text);
    Ok(1)
}

fn encoding_util_deserialize_json(state: &mut LuaState) -> LuaResult<u32> {
    let Some(source) = val_to_string(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&source) else {
        return Ok(0);
    };
    let value = json_to_lua_value(state, json);
    state.push(value);
    Ok(1)
}
