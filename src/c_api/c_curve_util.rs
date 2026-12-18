//! Native-identity curve handles used by C_CurveUtil and secure aura options.

const CURVES_LUA: &str = include_str!("c_curve_util/bootstrap.lua");

#[cfg(feature = "boolean-color-selection")]
const BOOLEAN_SELECTION_LUA: &str = r#"
local channels = {'r', 'g', 'b', 'a'}

local function require_color(value)
    if type(value) ~= 'table' then error('color table expected', 3) end
    for _, channel in ipairs(channels) do
        if type(value[channel]) ~= 'number' then
            error('color must contain numeric RGBA channels', 3)
        end
    end
end

local function select_boolean_value(condition, valueIfTrue, valueIfFalse)
    if type(condition) ~= 'boolean' then error('boolean expected', 3) end
    if condition then return valueIfTrue end
    return valueIfFalse
end

function C_CurveUtil.EvaluateColorFromBoolean(condition, valueIfTrue, valueIfFalse)
    require_color(valueIfTrue)
    require_color(valueIfFalse)
    local value = select_boolean_value(condition, valueIfTrue, valueIfFalse)
    return CreateColor(value.r, value.g, value.b, value.a)
end

function C_CurveUtil.EvaluateColorValueFromBoolean(condition, valueIfTrue, valueIfFalse)
    if type(valueIfTrue) ~= 'number' or type(valueIfFalse) ~= 'number' then
        error('numeric color components expected', 2)
    end
    return select_boolean_value(condition, valueIfTrue, valueIfFalse)
end
"#;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    use rilua::LuaApiMut;
    let install = lua.load_bytes(CURVES_LUA.as_bytes(), "@curve-util-bootstrap")?;
    let state = lua.state_mut();
    let is_forever = cfg!(feature = "client-wowforever");
    let arguments = [
        host_function(state, "CurveUtil.ReadInput", read_curve_input),
        host_function(state, "CurveUtil.WrapOutput", wrap_curve_output),
        host_function(state, "CurveUtil.HasSecretValue", curve_has_secret_value),
        rilua::Val::Bool(is_forever),
    ];
    lua.call_function(&install, &arguments)?;
    #[cfg(feature = "boolean-color-selection")]
    lua.exec(BOOLEAN_SELECTION_LUA)?;
    Ok(())
}

fn host_function(
    state: &mut rilua::vm::state::LuaState,
    name: &'static str,
    function: rilua::RustFn,
) -> rilua::Val {
    use rilua::vm::closure::{Closure, RustClosure};
    rilua::Val::Function(
        state
            .gc
            .alloc_closure(Closure::Rust(RustClosure::new(function, name))),
    )
}

/// `(plain, isSecret)` for a curve input. Documented `AllowedWhenUntainted`:
/// only untainted callers may pass secrets.
fn read_curve_input(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let value = crate::lua_bridge::stack_val(state, 1);
    let secret = rilua::table_security::is_secret_value(state, value);
    let plain = rilua::table_security::unwrap_secret(state, value)?;
    state.push(plain);
    state.push(rilua::Val::Bool(secret));
    Ok(2)
}

/// INFERRED: a secret input yields a secret result.
fn wrap_curve_output(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let value = rilua::table_security::wrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    state.push(value);
    Ok(1)
}

fn value_has_secret(state: &rilua::vm::state::LuaState, value: rilua::Val, depth: u8) -> bool {
    if rilua::table_security::is_secret_value(state, value) {
        return true;
    }
    if depth >= 2 {
        return false;
    }
    let rilua::Val::Table(reference) = value else {
        return false;
    };
    let Some(table) = state.gc.tables.get(reference) else {
        return false;
    };
    let mut key = rilua::Val::Nil;
    while let Ok(Some((next_key, next_value))) = table.next(key, &state.gc.string_arena) {
        if value_has_secret(state, next_key, depth + 1)
            || value_has_secret(state, next_value, depth + 1)
        {
            return true;
        }
        key = next_key;
    }
    false
}

fn curve_has_secret_value(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let secret = value_has_secret(state, crate::lua_bridge::stack_val(state, 1), 0);
    state.push(rilua::Val::Bool(secret));
    Ok(1)
}

pub(crate) fn evaluate_curve_value(
    state: &mut rilua::vm::state::LuaState,
    curve: rilua::Val,
    value: f64,
) -> rilua::LuaResult<rilua::Val> {
    use crate::lua_api::methods::{call_function_state, create_string};
    let is_curve = is_curve_object(state, curve, "LuaCurveObject")
        || is_curve_object(state, curve, "LuaColorCurveObject");
    if !is_curve {
        return Err(rilua::runtime_error("expected LuaCurveObjectBase"));
    }
    let key = create_string(state, "Evaluate");
    let evaluate = state.gettable(curve, key)?;
    call_function_state(state, evaluate, &[curve, rilua::Val::Num(value)])
}

pub(crate) fn is_curve_object(
    state: &mut rilua::vm::state::LuaState,
    value: rilua::Val,
    kind: &str,
) -> bool {
    use crate::lua_api::methods::{create_string, registry_get, table_get};
    let rilua::Val::Userdata(_) = value else {
        return false;
    };
    let rilua::Val::Table(objects) = registry_get(state, "__wow_curve_objects") else {
        return false;
    };
    let entry = state
        .gc
        .tables
        .get(objects)
        .map(|table| table.get(value, &state.gc.string_arena));
    let Some(entry) = entry else { return false };
    table_get(state, entry, "kind") == create_string(state, kind)
}
