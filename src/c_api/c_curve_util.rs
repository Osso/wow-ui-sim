//! Native-identity curve handles used by C_CurveUtil and secure aura options.

const CURVES_LUA: &str = include_str!("c_curve_util/bootstrap.lua");

#[cfg(feature = "boolean-color-selection")]
const BOOLEAN_SELECTION_LUA: &str = r#"
local newColor = ...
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
    return newColor(value.r, value.g, value.b, value.a)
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
    let new_color = host_function(state, "CurveUtil.NewColor", new_curve_color);
    let arguments = [
        host_function(state, "CurveUtil.ReadInput", read_curve_input),
        host_function(state, "CurveUtil.WrapOutput", wrap_curve_output),
        host_function(state, "CurveUtil.ReadNumber", read_curve_number),
        new_color,
        rilua::Val::Bool(is_forever),
    ];
    lua.call_function(&install, &arguments)?;
    #[cfg(feature = "boolean-color-selection")]
    {
        let install =
            lua.load_bytes(BOOLEAN_SELECTION_LUA.as_bytes(), "@boolean-color-selection")?;
        lua.call_function(&install, &[new_color])?;
    }
    #[cfg(modern_retail_api)]
    super::helpers::register_methods(
        lua.state_mut(),
        "C_CurveUtil",
        &[("EvaluateGameCurve", evaluate_game_curve)],
    )?;
    Ok(())
}

/// Before the first and after the last point the end value applies, as in the item levels that use
/// the same tables. INFERRED: 0 for an unknown curve.
#[cfg(modern_retail_api)]
fn evaluate_game_curve(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let curve_id = u32::from_stack(state, 1)?;
    let input = f64::from_stack(state, 2)?;
    let value = super::item_descriptor::game_curve_value(curve_id, input as f32).unwrap_or(0.0);
    state.push(rilua::Val::Num(f64::from(value)));
    Ok(1)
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

fn new_curve_color(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let rgba = [1, 2, 3, 4].map(|index| crate::lua_bridge::stack_val(state, index));
    let color = super::c_ui_color::new_color_from_values(state, rgba);
    state.push(color);
    Ok(1)
}

/// Read a stored coordinate for trusted evaluation, including a secret numeric payload.
fn read_curve_number(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let number = match crate::lua_bridge::stack_val(state, 1) {
        rilua::Val::Num(number) => number,
        value => rilua::table_security::inspect_host_secret_number(state, value, Ok)?,
    };
    state.push(rilua::Val::Num(number));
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
