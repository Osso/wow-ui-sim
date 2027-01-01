use rilua::{LuaResult, runtime_error};
pub(super) use sim_base::c_api::numeric_rule_formatter::model::Breakpoint;
pub(super) use sim_base::c_api::numeric_rule_formatter::model::Component;
pub(super) use sim_base::c_api::numeric_rule_formatter::model::Rounding;
pub(super) use sim_base::c_api::numeric_rule_formatter::model::finite;

pub(super) fn validate_format(format: &str, component_count: Option<usize>) -> LuaResult<()> {
    let bytes = format.as_bytes();
    let mut position = 0;
    let mut conversions = 0;
    while position < bytes.len() {
        if bytes[position] != b'%' {
            position += 1;
            continue;
        }
        position += 1;
        if bytes.get(position) == Some(&b'%') {
            position += 1;
            continue;
        }
        position = numeric_conversion_end(bytes, position)?;
        conversions += 1;
    }
    let valid_count = component_count.map_or(conversions <= 1, |count| conversions == count);
    if !valid_count {
        return Err(runtime_error(
            "NumericRuleFormatter format/component count mismatch",
        ));
    }
    Ok(())
}

fn numeric_conversion_end(bytes: &[u8], mut position: usize) -> LuaResult<usize> {
    while bytes
        .get(position)
        .is_some_and(|byte| b"-+ #0.123456789".contains(byte))
    {
        position += 1;
    }
    if bytes
        .get(position)
        .is_some_and(|byte| b"diouxXeEfgG".contains(byte))
    {
        Ok(position + 1)
    } else {
        Err(runtime_error(
            "NumericRuleFormatter format must use numeric conversion specifiers",
        ))
    }
}
