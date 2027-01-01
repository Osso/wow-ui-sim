pub mod model;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::registry_get;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use model::Breakpoint;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub const PRINTF: &str = "__wow_numeric_rule_printf";

#[derive(Clone, Debug, Default)]
pub struct NumericRuleFormatter {
    pub rules: Vec<Breakpoint>,
}

pub fn formatter(state: &LuaState, object: Val) -> LuaResult<&NumericRuleFormatter> {
    let Val::Userdata(reference) = object else {
        return Err(runtime_error(
            "NumericRuleFormatter method requires formatter self",
        ));
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|value| value.downcast_ref())
        .ok_or_else(|| runtime_error("incompatible NumericRuleFormatter receiver"))
}

/// Test actual host-owned identity, not the public FormatNumber property.
pub fn is_formatter(state: &LuaState, object: Val) -> bool {
    formatter(state, object).is_ok()
}

pub(crate) fn format_stack_input(state: &mut LuaState, object: Val) -> LuaResult<Val> {
    let input = read_format_input(state)?;
    format_value(state, object, input)
}

/// Native dispatch only: decoded numbers cannot reach a replaced Lua FormatNumber.
pub(crate) fn format_value(state: &mut LuaState, object: Val, input: f64) -> LuaResult<Val> {
    let input = model::finite(input)?;
    let rules = &formatter(state, object)?.rules;
    let end = rules.partition_point(|rule| rule.threshold <= input);
    let rule = end
        .checked_sub(1)
        .and_then(|index| rules.get(index))
        .cloned()
        .ok_or_else(|| runtime_error("NumericRuleFormatter has no matching breakpoint"))?;
    let numbers = rule.arguments(input)?;
    apply_format(state, &rule.format, &numbers)
}

fn read_format_input(state: &LuaState) -> LuaResult<f64> {
    let value = stack_val(state, 2);
    if !rilua::table_security::is_secret_value(state, value) {
        return f64::from_stack(state, 2);
    }
    match rilua::table_security::unwrap_secret(state, value)? {
        Val::Num(number) => Ok(number),
        _ => Err(runtime_error(
            "NumericRuleFormatter secret input must contain a number",
        )),
    }
}

pub fn apply_format(state: &mut LuaState, format: &str, numbers: &[f64]) -> LuaResult<Val> {
    let mut args = Vec::with_capacity(numbers.len() + 1);
    args.push(create_string(state, format));
    args.extend(numbers.iter().copied().map(Val::Num));
    let printf = registry_get(state, PRINTF);
    let Val::Function(reference) = printf else {
        return Err(runtime_error(
            "numeric rule formatter requires native string.format",
        ));
    };
    let native = matches!(
        state.gc.closures.get(reference),
        Some(rilua::vm::closure::Closure::Rust(_))
    );
    if !native {
        return Err(runtime_error(
            "numeric rule formatter requires native string.format",
        ));
    }
    call_function_state(state, printf, &args)
}
