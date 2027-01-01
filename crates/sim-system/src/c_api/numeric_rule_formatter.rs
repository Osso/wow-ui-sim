//! Stateful numeric rule formatters exposed through `C_StringUtil`.

use sim_base::c_api::numeric_rule_formatter::NumericRuleFormatter;
use sim_base::c_api::numeric_rule_formatter::PRINTF;
use sim_base::c_api::numeric_rule_formatter::apply_format;
use sim_base::c_api::numeric_rule_formatter::formatter;
mod config;
pub mod model;

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::registry_get;
use crate::lua_api::methods::registry_set;
use crate::lua_api::methods::table_get;
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use model::Breakpoint;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

const METATABLE: &str = "NumericRuleFormatter";

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if registry_get(state, PRINTF) == Val::Nil {
        let strings = table_get(state, Val::Table(state.global), "string");
        let format = table_get(state, strings, "format");
        if !matches!(format, Val::Function(_)) {
            return Err(runtime_error(
                "numeric rule formatter requires string.format",
            ));
        }
        registry_set(state, PRINTF, format);
    }
    table_set_rust_fn_static(state, namespace, "CreateNumericRuleFormatter", create)?;
    register_rounding_enum(state)
}

fn register_rounding_enum(state: &mut LuaState) -> LuaResult<()> {
    let enums = ensure_namespace(state, "Enum")?;
    let values = Val::Table(crate::c_api::ensure_namespace_table_field(
        state,
        enums,
        "NumericRuleFormatRounding",
    )?);
    for (name, value) in [("Nearest", 0.0), ("Up", 1.0), ("Down", 2.0)] {
        crate::c_api::set_namespace_member(state, values, name, Val::Num(value))?;
    }
    let enum_meta = ensure_namespace(state, "EnumMeta")?;
    let metadata = Val::Table(crate::c_api::ensure_namespace_table_field(
        state,
        enum_meta,
        "NumericRuleFormatRounding",
    )?);
    for (name, value) in [("MinValue", 0.0), ("MaxValue", 2.0), ("NumValues", 3.0)] {
        crate::c_api::set_namespace_member(state, metadata, name, Val::Num(value))?;
    }
    Ok(())
}

fn push_formatter(state: &mut LuaState, formatter: NumericRuleFormatter) -> LuaResult<u32> {
    if let Some(prepared) = crate::c_api::luaobject::prepare_type(state, METATABLE)? {
        for (name, method) in [
            ("AddBreakpoint", add_breakpoint as rilua::RustFn),
            ("ClearBreakpoints", clear_breakpoints),
            ("Copy", copy),
            ("GetBreakpoints", get_breakpoints),
            ("SetBreakpoints", set_breakpoints),
        ] {
            table_set_rust_fn_static(state, prepared.methods, name, method)?;
        }
        let shared = crate::c_api::numeric_formatter::shared_format_number(state);
        crate::lua_api::methods::table_set_static(
            state,
            Val::Table(prepared.methods),
            "FormatNumber",
            shared,
        );
    }
    let object = crate::c_api::luaobject::allocate_object(state, METATABLE, formatter)?;
    state.push(object);
    Ok(1)
}

fn create(state: &mut LuaState) -> LuaResult<u32> {
    push_formatter(state, NumericRuleFormatter::default())
}

fn formatter_mut(state: &mut LuaState) -> LuaResult<&mut NumericRuleFormatter> {
    let Val::Userdata(reference) = stack_val(state, 1) else {
        return Err(runtime_error(
            "NumericRuleFormatter method requires formatter self",
        ));
    };
    state
        .gc
        .userdata
        .get_mut(reference)
        .and_then(|value| value.downcast_mut())
        .ok_or_else(|| runtime_error("incompatible NumericRuleFormatter receiver"))
}

fn validate_printf(state: &mut LuaState, rule: &Breakpoint) -> LuaResult<()> {
    let count = rule.components.as_ref().map_or(1, Vec::len);
    apply_format(state, &rule.format, &vec![0.0; count])?;
    Ok(())
}

fn set_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    formatter(state, stack_val(state, 1))?;
    let rules = config::read_breakpoints(state, stack_val(state, 2))?;
    for rule in &rules {
        validate_printf(state, rule)?;
    }
    formatter_mut(state)?.rules = rules;
    Ok(0)
}

fn add_breakpoint(state: &mut LuaState) -> LuaResult<u32> {
    formatter(state, stack_val(state, 1))?;
    let rule = config::read_breakpoint(state, stack_val(state, 2))?;
    validate_printf(state, &rule)?;
    let rules = &mut formatter_mut(state)?.rules;
    let position = rules.binary_search_by(|existing| existing.threshold.total_cmp(&rule.threshold));
    match position {
        Ok(_) => Err(runtime_error(
            "NumericRuleFormatter duplicate thresholds are unsupported",
        )),
        Err(index) => {
            rules.insert(index, rule);
            Ok(0)
        }
    }
}

fn clear_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    formatter_mut(state)?.rules.clear();
    Ok(0)
}

fn get_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    let rules = formatter(state, stack_val(state, 1))?.rules.clone();
    let result = config::write_breakpoints(state, &rules);
    state.push(result);
    Ok(1)
}

fn copy(state: &mut LuaState) -> LuaResult<u32> {
    let copied = formatter(state, stack_val(state, 1))?.clone();
    push_formatter(state, copied)
}
