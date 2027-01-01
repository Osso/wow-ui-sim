//! C_StringUtil: string escaping helpers used by Blizzard diagnostics.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{create_string, create_string_bytes, val_to_string};
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

use super::helpers::ensure_namespace;

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
mod hyperlinks;

pub fn register_c_string_util(state: &mut LuaState) -> LuaResult<()> {
    super::seconds_formatter::register_enums(state)?;
    let namespace = ensure_namespace(state, "C_StringUtil")?;
    register_string_helpers(state, namespace)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    register_retail_12_0_0_helpers(state, namespace)?;
    register_formatting_helpers(state, namespace)?;
    Ok(())
}

fn register_functions(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    functions: &[(&'static str, rilua::RustFn)],
) -> LuaResult<()> {
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn register_string_helpers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_functions(
        state,
        ns,
        &[("EscapeQuotedCodes", c_string_util_escape_quoted_codes)],
    )?;
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        register_functions(
            state,
            ns,
            &[
                (
                    "EscapeLuaFormatString",
                    c_string_util_escape_lua_format_string,
                ),
                ("EscapeLuaPatterns", c_string_util_escape_lua_patterns),
                ("WrapString", c_string_util_wrap_string),
            ],
        )?;
    }
    Ok(())
}

// Forever declares these Retail signatures (StringUtilDocumentation.lua:10-203);
// shape VERIFIED at :153, semantics INFERRED from the markup-stripping model.
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn register_retail_12_0_0_helpers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_functions(
        state,
        ns,
        &[
            (
                "RemoveContiguousSpaces",
                c_string_util_remove_contiguous_spaces,
            ),
            ("TruncateWhenZero", c_string_util_truncate_when_zero),
            ("StripHyperlinks", c_string_util_strip_hyperlinks),
            ("FloorToNearestString", floor_to_nearest_string),
            ("RoundToNearestString", round_to_nearest_string),
        ],
    )
}

fn register_formatting_helpers(state: &mut LuaState, _ns: GcRef<Table>) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    register_functions(
        state,
        _ns,
        &[("StripTextureMarkupForLooseFiles", strip_loose_file_textures)],
    )?;
    #[cfg(any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    super::numeric_rule_formatter::register(state, _ns)?;
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    super::abbreviated_number_formatter::register(state, _ns)?;
    super::abbreviated_number_formatter::register_config(state)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn strip_loose_file_textures(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    let stripped = hyperlinks::strip_loose_file_textures(&text);
    let value = create_string(state, &stripped);
    state.push(value);
    Ok(1)
}

pub fn c_string_util_escape_quoted_codes(state: &mut LuaState) -> LuaResult<u32> {
    let Some(input) = val_to_string(state, stack_val(state, 1)) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let escaped = input.replace('|', "||");
    let escaped_value = create_string(state, &escaped);
    state.push(escaped_value);
    Ok(1)
}

pub fn c_string_util_escape_lua_format_string(state: &mut LuaState) -> LuaResult<u32> {
    transform_string_bytes(state, escape_lua_format_string)
}

pub fn c_string_util_escape_lua_patterns(state: &mut LuaState) -> LuaResult<u32> {
    transform_string_bytes(state, escape_lua_patterns)
}

pub fn c_string_util_wrap_string(state: &mut LuaState) -> LuaResult<u32> {
    let Some(infix) = string_bytes(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    if infix.is_empty() {
        let empty_value = create_string_bytes(state, b"");
        state.push(empty_value);
        return Ok(1);
    }

    let prefix = string_bytes(state, 2).unwrap_or_default();
    let suffix = string_bytes(state, 3).unwrap_or_default();
    let mut wrapped = Vec::with_capacity(prefix.len() + infix.len() + suffix.len());
    wrapped.extend(prefix);
    wrapped.extend(infix);
    wrapped.extend(suffix);
    let wrapped_value = create_string_bytes(state, &wrapped);
    state.push(wrapped_value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_string_util_remove_contiguous_spaces(state: &mut LuaState) -> LuaResult<u32> {
    let input = string_bytes(state, 1)
        .ok_or_else(|| runtime_error("RemoveContiguousSpaces expects string text"))?;
    let Val::Num(limit) = stack_val(state, 2) else {
        return Err(runtime_error(
            "RemoveContiguousSpaces expects numeric maxAllowedSpaces",
        ));
    };
    // Simulator policy; native invalid-limit validation remains unverified.
    let valid_limit = limit.is_finite() && limit >= 0.0 && limit.fract() == 0.0;
    if !valid_limit {
        return Err(runtime_error(
            "maxAllowedSpaces must be a finite nonnegative integer",
        ));
    }
    let max_spaces = limit.min(input.len() as f64) as usize;
    let trimmed = truncate_ascii_space_runs(&input, max_spaces);
    let result = create_string_bytes(state, &trimmed);
    state.push(result);
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_string_util_truncate_when_zero(state: &mut LuaState) -> LuaResult<u32> {
    // Strict numeric validation is simulator policy, not native conformance.
    let Val::Num(number) = stack_val(state, 1) else {
        return Err(runtime_error("TruncateWhenZero expects a number"));
    };
    if !number.is_finite() {
        return Err(runtime_error("TruncateWhenZero expects a finite number"));
    }
    let integer = number.floor();
    let text = if integer == 0.0 {
        String::new()
    } else {
        format!("{integer:.0}")
    };
    let result = create_string(state, &text);
    state.push(result);
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_string_util_strip_hyperlinks(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Str(_) = stack_val(state, 1) else {
        return Err(runtime_error("StripHyperlinks expects string text"));
    };
    let text = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("StripHyperlinks expects UTF-8 text"))?;
    // Ordinary Lua truthiness is simulator policy for optional flags.
    let enabled = |index| !matches!(stack_val(state, index), Val::Nil | Val::Bool(false));
    let options = hyperlinks::StripHyperlinksOptions {
        maintain_color: enabled(2),
        maintain_brackets: enabled(3),
        strip_newlines: enabled(4),
        maintain_atlases: enabled(5),
        maintain_textures: enabled(6),
    };
    let stripped = hyperlinks::strip_hyperlinks(&text, &options);
    let result = create_string(state, &stripped);
    state.push(result);
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn truncate_ascii_space_runs(input: &[u8], max_spaces: usize) -> Vec<u8> {
    let mut spaces = 0;
    input
        .iter()
        .copied()
        .filter(|&byte| {
            if byte != b' ' {
                spaces = 0;
                return true;
            }
            if spaces == max_spaces {
                return false;
            }
            spaces += 1;
            true
        })
        .collect()
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn floor_to_nearest_string(state: &mut LuaState) -> LuaResult<u32> {
    format_integer(state, f64::floor)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn round_to_nearest_string(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: nearest integer with ties toward positive infinity, like floor(n + .5).
    format_integer(state, |number| (number + 0.5).floor())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn format_integer(state: &mut LuaState, round: fn(f64) -> f64) -> LuaResult<u32> {
    let number = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(number) = number else {
        return Err(runtime_error("integer formatting requires a number"));
    };
    // INFERRED: reject nonfinite inputs; native invalid-input policy is unverified.
    if !number.is_finite() {
        return Err(runtime_error("integer formatting requires a finite number"));
    }
    let rounded = round(number);
    let text = if rounded == 0.0 {
        "0".to_owned()
    } else {
        format!("{rounded:.0}")
    };
    let result = create_string(state, &text);
    state.push(result);
    Ok(1)
}

fn transform_string_bytes(state: &mut LuaState, transform: fn(&[u8]) -> Vec<u8>) -> LuaResult<u32> {
    let Some(input) = string_bytes(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let transformed = transform(&input);
    let transformed_value = create_string_bytes(state, &transformed);
    state.push(transformed_value);
    Ok(1)
}

fn string_bytes(state: &LuaState, index: i32) -> Option<Vec<u8>> {
    let Val::Str(string_ref) = stack_val(state, index) else {
        return None;
    };
    state
        .gc
        .string_arena
        .get(string_ref)
        .map(|string| string.data().to_vec())
}

fn escape_lua_format_string(input: &[u8]) -> Vec<u8> {
    escape_ascii_characters(input, &[b'%'])
}

fn escape_lua_patterns(input: &[u8]) -> Vec<u8> {
    escape_ascii_characters(input, b"^$()%.[]*+-?")
}

fn escape_ascii_characters(input: &[u8], characters: &[u8]) -> Vec<u8> {
    let mut escaped = Vec::with_capacity(input.len());
    for &byte in input {
        if characters.contains(&byte) {
            escaped.push(b'%');
        }
        escaped.push(byte);
    }
    escaped
}
