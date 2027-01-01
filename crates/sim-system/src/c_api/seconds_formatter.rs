//! C API-owned opaque SecondsFormatter handles and private native rendering.
use sim_base::c_api::seconds_formatter::FORMAT_NUMBER;
use sim_base::c_api::seconds_formatter::IDENTITY;
#[cfg(feature = "native-duration-formatting")]
pub mod render;
#[cfg(feature = "native-duration-formatting")]
pub mod units;

use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::{
    create_string, create_table, registry_set, table_set, table_set_static,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

fn publish_values(
    state: &mut LuaState,
    name: &'static str,
    fields: &[(&'static str, f64)],
) -> LuaResult<()> {
    // A fresh table replaces any compatibility enum published earlier, so only
    // the documented fields remain (SecondsFormatterSharedDocumentation.lua:6-16).
    let enums = super::helpers::ensure_namespace(state, "Enum")?;
    let values = create_table(state);
    for &(key, value) in fields {
        table_set_static(state, values, key, Val::Num(value));
    }
    crate::c_api::set_namespace_member(state, Val::Table(enums), name, values)
}

fn publish_metadata(
    state: &mut LuaState,
    namespace: &'static str,
    name: &'static str,
) -> LuaResult<()> {
    let namespace = super::helpers::ensure_namespace(state, namespace)?;
    let metadata = Val::Table(crate::c_api::ensure_namespace_table_field(
        state, namespace, name,
    )?);
    for (key, value) in [("MinValue", 0.0), ("MaxValue", 2.0), ("NumValues", 3.0)] {
        crate::c_api::set_namespace_member(state, metadata, key, Val::Num(value))?;
    }
    Ok(())
}

pub(crate) fn register_enums(state: &mut LuaState) -> LuaResult<()> {
    if cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    )) {
        publish_values(
            state,
            "SecondsFormatterIntervalWhitespace",
            &[
                ("Preserve", 0.0),
                ("Strip", 1.0),
                ("StripIgnoreLocale", 2.0),
            ],
        )?;
        publish_metadata(state, "EnumMeta", "SecondsFormatterIntervalWhitespace")?;
    }
    #[cfg(feature = "native-duration-formatting")]
    {
        publish_values(
            state,
            "SecondsFormatterAbbreviation",
            &[("None", 0.0), ("Truncate", 1.0), ("OneLetter", 2.0)],
        )?;
        publish_metadata(state, "Enum", "SecondsFormatterAbbreviationMeta")?;
    }
    Ok(())
}

pub fn private_callback(state: &mut LuaState, name: &'static str, function: rilua::RustFn) -> Val {
    let closure = Closure::Rust(RustClosure::new(function, name));
    let callback = Val::Function(state.gc.alloc_closure(closure));
    state.push(callback);
    callback
}

pub fn new_configuration(state: &mut LuaState) -> LuaResult<u32> {
    let values = create_table(state);
    state.push(values);
    for (key, value) in [
        ("approximationSeconds", 0.0),
        ("millisecondsThreshold", 0.0),
        ("stripIntervalWhitespace", 0.0),
        ("minInterval", 0.0),
        ("maxInterval", 3.0),
        ("desiredUnitCount", 1.0),
        // Enum.SecondsFormatterRounding.Truncate, the formatter's effective default.
        ("rounding", 1.0),
    ] {
        table_set_static(state, values, key, Val::Num(value));
    }
    // INFERRED: interval promotion stays on, preserving the formatter's prior output.
    table_set_static(state, values, "canRoundUpIntervals", Val::Bool(true));
    table_set_static(state, values, "convertToLower", Val::Bool(false));
    Ok(1)
}

pub fn write_configuration(state: &mut LuaState) -> LuaResult<u32> {
    let values @ Val::Table(_) = stack_val(state, 1) else {
        return Err(runtime_error(
            "SecondsFormatter requires private configuration storage",
        ));
    };
    let key = String::from_stack(state, 2)?;
    let valid = matches!(
        key.as_str(),
        "approximationSeconds"
            | "millisecondsThreshold"
            | "stripIntervalWhitespace"
            | "minInterval"
            | "maxInterval"
            | "desiredUnitCount"
            | "defaultAbbreviation"
            | "rounding"
            | "canRoundUpLastUnit"
            | "canRoundUpIntervals"
            | "convertToLower"
            | "minIntervalCurve"
            | "maxIntervalCurve"
            | "desiredUnitCountCurve"
    );
    if !valid {
        return Err(runtime_error(
            "unknown SecondsFormatter configuration field",
        ));
    }
    let value = stack_val(state, 3);
    if rilua::table_security::is_secret_value(state, value) {
        return Err(runtime_error(
            "secret SecondsFormatter configuration is not modeled",
        ));
    }
    // Native-owned configuration is not an addon Lua slot. This private write
    // never unwraps values or clears stack/closure taint; callback objects keep
    // their original identity and taint. Format input has its own checked path.
    table_set(state, values, &key, value);
    Ok(0)
}

fn read_format_input(state: &LuaState, input: Val) -> LuaResult<(f64, bool)> {
    let secret = rilua::table_security::is_secret_value(state, input);
    let value = rilua::table_security::unwrap_secret(state, input)?;
    let Val::Num(number) = value else {
        return Err(runtime_error("SecondsFormatter requires a finite number"));
    };
    if !number.is_finite() {
        return Err(runtime_error("SecondsFormatter requires a finite number"));
    }
    Ok((number, secret))
}

pub fn read_number(state: &mut LuaState) -> LuaResult<u32> {
    let (number, secret) = read_format_input(state, stack_val(state, 1))?;
    state.push(Val::Num(number));
    state.push(Val::Bool(secret));
    Ok(2)
}

/// Call `function` with the other arguments. The native formatter evaluates a curve itself, so
/// the taint of the curve does not stay with the formatter.
pub fn native_scope(state: &mut LuaState) -> LuaResult<u32> {
    let function = stack_val(state, 1);
    let arguments: Vec<Val> = (state.base + 1..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    let result = crate::lua_api::taint::keep_frame_taint(state, |state| {
        call_function_state(state, function, &arguments)
    })?;
    state.push(result);
    Ok(1)
}

pub fn render_numeric_text(state: &mut LuaState) -> LuaResult<u32> {
    let (number, secret) = read_format_input(state, stack_val(state, 1))?;
    // Match primitive Lua number text without invoking a number __tostring callback.
    let text = format!("{}", Val::Num(number));
    let result = if secret {
        rilua::table_security::wrap_host_secret_string(state, &text)
    } else {
        create_string(state, &text)
    };
    state.push(result);
    Ok(1)
}

pub fn wrap_value(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::wrap_secret(state, stack_val(state, 1))?;
    state.push(value);
    Ok(1)
}

pub fn publish_retail_secure_factory(lua: &mut rilua::Lua) -> crate::Result<()> {
    // VERIFIED — native publication creates distinct function objects. Evidence: pr46-49-decomp-answers.md, section R88g.3.q3.
    // This wrapper keeps one simulator configuration store without sharing identity.
    if !matches!(
        crate::lua_api::methods::registry_get(lua.state_mut(), "__secureenv"),
        Val::Table(_)
    ) {
        return Ok(());
    }

    let secure_factory = create_retail_secure_factory(lua)?;
    let secure_namespace = super::ensure_secure_namespace(lua.state_mut(), "C_StringUtil")?;
    table_set_static(
        lua.state_mut(),
        Val::Table(secure_namespace),
        "CreateSecondsFormatter",
        secure_factory,
    );
    Ok(())
}

fn create_retail_secure_factory(lua: &mut rilua::Lua) -> crate::Result<Val> {
    let namespace = LuaApiMut::get_global_val(lua, "C_StringUtil");
    let factory = crate::lua_api::methods::table_get_static(
        lua.state_mut(),
        namespace,
        "CreateSecondsFormatter",
    );
    let Val::Function(_) = factory else {
        return Err(runtime_error(
            "C_StringUtil.CreateSecondsFormatter must exist before secure publication",
        )
        .into());
    };
    create_secure_factory_wrapper(lua, factory)
}

fn create_secure_factory_wrapper(lua: &mut rilua::Lua, factory: Val) -> crate::Result<Val> {
    const WRAPPER: &[u8] = b"local factory = ...\nreturn function(...) return factory(...) end";

    let chunk = lua.load_bytes(WRAPPER, "@seconds-formatter-secure-factory")?;
    let wrappers = lua.call_function(&chunk, &[factory])?;
    let [secure_factory @ Val::Function(_)] = wrappers.as_slice() else {
        return Err(
            runtime_error("secure SecondsFormatter factory wrapper was not created").into(),
        );
    };
    Ok(*secure_factory)
}

pub fn retain_host_dispatch(state: &mut LuaState, results: &[Val]) -> LuaResult<()> {
    let [identity @ Val::Function(_), format @ Val::Function(_)] = results else {
        return Err(runtime_error(
            "SecondsFormatter bootstrap requires identity and FormatNumber functions",
        ));
    };
    // Store only captured functions, never a Lua-visible configuration table.
    registry_set(state, IDENTITY, *identity);
    registry_set(state, FORMAT_NUMBER, *format);
    Ok(())
}
