//! Global names of the `string`, `math` and `table` functions. Later clients define them in
//! `Blizzard_SharedXMLBase/Compat.lua`; the stock 3.3.5 files only call them.

use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, usage_error};
use crate::lua_api::methods::table_get;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

/// Global name, library and member: both names have the same function.
const MEMBERS: &[(&str, &str, &str)] = &[
    ("gsub", "string", "gsub"),
    ("strbyte", "string", "byte"),
    ("strchar", "string", "char"),
    ("strfind", "string", "find"),
    ("strlen", "string", "len"),
    ("strlower", "string", "lower"),
    ("strmatch", "string", "match"),
    ("strrep", "string", "rep"),
    ("strrev", "string", "reverse"),
    ("strupper", "string", "upper"),
    ("abs", "math", "abs"),
    ("ceil", "math", "ceil"),
    ("deg", "math", "deg"),
    ("exp", "math", "exp"),
    ("floor", "math", "floor"),
    ("frexp", "math", "frexp"),
    ("ldexp", "math", "ldexp"),
    ("log", "math", "log"),
    ("log10", "math", "log10"),
    ("max", "math", "max"),
    ("min", "math", "min"),
    ("mod", "math", "fmod"),
    ("rad", "math", "rad"),
    ("random", "math", "random"),
    ("sqrt", "math", "sqrt"),
    ("sort", "table", "sort"),
];

/// INFERRED: these take and give degrees. The stock UI calls `sin(elapsed * 360)`, and
/// `Compat.lua` of the later clients converts in the same way.
const DEGREES: &[(&str, RustFn)] = &[
    ("acos", |state| give(state, |x| x.acos().to_degrees())),
    ("asin", |state| give(state, |x| x.asin().to_degrees())),
    ("atan", |state| give(state, |x| x.atan().to_degrees())),
    ("atan2", |state| {
        let x = number(state, 2)?;
        give(state, |y| y.atan2(x).to_degrees())
    }),
    ("cos", |state| give(state, |x| x.to_radians().cos())),
    ("sin", |state| give(state, |x| x.to_radians().sin())),
    ("tan", |state| give(state, |x| x.to_radians().tan())),
];

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, library, member) in MEMBERS {
        let table = lua.get_global_val(library);
        let function = table_get(lua.state_mut(), table, member);
        lua.set_global_val(name, function)?;
    }
    for &(name, function) in DEGREES {
        LuaApiMut::register_function(lua, name, function)?;
    }
    lua.set_global_val("PI", Val::Num(std::f64::consts::PI))
}

fn number(state: &LuaState, index: i32) -> LuaResult<f64> {
    coerce_number(state, stack_val(state, index))
        .ok_or_else(|| usage_error(state, index, "number expected"))
}

fn give(state: &mut LuaState, calculate: impl FnOnce(f64) -> f64) -> LuaResult<u32> {
    let result = calculate(number(state, 1)?);
    state.push(Val::Num(result));
    Ok(1)
}
