use crate::lua_api::methods::{create_string, create_table, table_set, table_set_num};
use rilua::{Val, vm::state::LuaState};

pub(crate) fn allocate_lua_value_from_json(state: &mut LuaState, value: &serde_json::Value) -> Val {
    match value {
        serde_json::Value::Null => Val::Nil,
        serde_json::Value::Bool(value) => Val::Bool(*value),
        serde_json::Value::Number(value) => Val::Num(
            value
                .as_f64()
                .expect("serde_json numbers must convert to Lua numbers"),
        ),
        serde_json::Value::String(value) => create_string(state, value),
        serde_json::Value::Array(values) => allocate_lua_table_from_json_array(state, values),
        serde_json::Value::Object(values) => allocate_lua_table_from_json_object(state, values),
    }
}

fn allocate_lua_table_from_json_array(state: &mut LuaState, values: &[serde_json::Value]) -> Val {
    let table = create_table(state);
    let Val::Table(reference) = table else {
        unreachable!("new Lua table must be a table");
    };
    for (index, value) in values.iter().enumerate() {
        let value = allocate_lua_value_from_json(state, value);
        table_set_num(state, reference, (index + 1) as f64, value);
    }
    table
}

fn allocate_lua_table_from_json_object(
    state: &mut LuaState,
    values: &serde_json::Map<String, serde_json::Value>,
) -> Val {
    let table = create_table(state);
    for (key, value) in values {
        let value = allocate_lua_value_from_json(state, value);
        table_set(state, table, key.as_str(), value);
    }
    table
}
