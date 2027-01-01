use super::{FastHandlerRef, FastLiteralValue, is_fast_handler_path, is_fast_identifier};

#[path = "parser_global_dispatch.rs"]
mod parser_global_dispatch;
#[path = "parser_global_tooltip.rs"]
mod parser_global_tooltip;

pub(super) use self::parser_global_dispatch::parse_global_family;
pub(super) use self::parser_global_tooltip::{
    parse_conditional_tooltip, parse_global_tooltip_set_owner_then_set_text,
    parse_global_tooltip_set_owner_then_set_text_literal,
};

fn parse_local_global_path_conditional_method(stmt: &str) -> Option<(&str, &str)> {
    let stmt = stmt.trim();
    let remainder = stmt.strip_prefix("local ")?;
    let (local_name, remainder) = remainder.split_once('=')?;
    let local_name = local_name.trim();
    if !is_fast_identifier(local_name) {
        return None;
    }
    let target_path = remainder.trim();
    let (target_path, _tail) = target_path
        .split_once('\n')
        .or_else(|| target_path.split_once("if"))?;
    let target_path = target_path.trim();
    let tail = stmt[stmt.find("if")?..].trim();
    let prefix = format!("if ({local_name}) then");
    let remainder = tail.strip_prefix(&prefix)?.trim_start();
    let body = remainder.strip_suffix("end")?.trim();
    let expected_prefix = format!("{local_name}:");
    let method_stmt = body.strip_prefix(&expected_prefix)?;
    let method_name = method_stmt
        .trim()
        .trim_end_matches(';')
        .strip_suffix("()")?
        .trim();
    (is_fast_handler_path(target_path) && is_fast_identifier(method_name))
        .then_some((target_path, method_name))
}

fn parse_inline_global_method(stmt: &str) -> Option<(&str, &str)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let args = args.strip_suffix(')')?.trim();
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path)
        && is_fast_identifier(method_name)
        && super::is_fast_passthrough_args(args))
    .then_some((target_path, method_name))
}

fn parse_inline_global_method_with_self_arg(stmt: &str) -> Option<(&str, &str)> {
    parse_inline_global_method_with_exact_args(stmt, "self")
}

fn parse_inline_global_method_with_exact_args<'a>(
    stmt: &'a str,
    expected_args: &str,
) -> Option<(&'a str, &'a str)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let args = args.strip_suffix(')')?.trim();
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path) && is_fast_identifier(method_name) && args == expected_args)
        .then_some((target_path, method_name))
}

fn parse_inline_global_method_with_self_string_arg(stmt: &str) -> Option<(&str, &str, &str)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let args = args.strip_suffix(')')?.trim();
    let (self_arg, raw_string_arg) = args.split_once(',')?;
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    let arg = super::parse_single_string_literal(raw_string_arg.trim())?;
    (is_fast_handler_path(target_path)
        && is_fast_identifier(method_name)
        && self_arg.trim() == "self")
        .then_some((target_path, method_name, arg))
}

fn parse_inline_global_method_with_self_string_number_number_args(
    stmt: &str,
) -> Option<(&str, &str, &str, f64, f64)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let args = args.strip_suffix(')')?.trim();
    let mut parts = args.split(',').map(str::trim);
    let self_arg = parts.next()?;
    let first = super::parse_single_string_literal(parts.next()?)?;
    let second = parts.next()?.parse::<f64>().ok()?;
    let third = parts.next()?.parse::<f64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path) && is_fast_identifier(method_name) && self_arg == "self")
        .then_some((target_path, method_name, first, second, third))
}

fn parse_inline_global_method_with_string_arg(stmt: &str) -> Option<(&str, &str, &str)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let arg = super::parse_single_string_literal(args.strip_suffix(')')?.trim())?;
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path) && is_fast_identifier(method_name)).then_some((
        target_path,
        method_name,
        arg,
    ))
}

fn parse_inline_global_method_with_global_arg(stmt: &str) -> Option<(&str, &str, &str)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let arg_path = args.strip_suffix(')')?.trim();
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path)
        && is_fast_identifier(method_name)
        && is_fast_handler_path(arg_path)
        && arg_path.split('.').next() != Some("self"))
    .then_some((target_path, method_name, arg_path))
}

fn parse_inline_global_method_with_global_self_method_self_method_bool_args(
    stmt: &str,
) -> Option<(&str, &str, &str, &str, &str, bool)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let args = args.strip_suffix(')')?.trim();
    let mut parts = args.split(',').map(str::trim);
    let first_arg_path = parts.next()?;
    let second = parts.next()?;
    let third = parts.next()?;
    let fourth = super::parse_single_bool_literal(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    let second_self_method = second.strip_prefix("self:")?.strip_suffix("()")?.trim();
    let third_self_method = third.strip_prefix("self:")?.strip_suffix("()")?.trim();
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path)
        && is_fast_identifier(method_name)
        && is_fast_handler_path(first_arg_path)
        && is_fast_identifier(second_self_method)
        && is_fast_identifier(third_self_method))
    .then_some((
        target_path,
        method_name,
        first_arg_path,
        second_self_method,
        third_self_method,
        fourth,
    ))
}

type GlobalMethodStringStringFunctionResultNumbers<'a> =
    (&'a str, &'a str, &'a str, &'a str, &'a str, f64, f64, f64);

fn parse_inline_global_method_with_string_string_function_result_and_three_number_args(
    stmt: &str,
) -> Option<GlobalMethodStringStringFunctionResultNumbers<'_>> {
    let parsed = parse_global_method_with_function_result_and_three_numbers(stmt)?;
    let (function_name, first, second) =
        parse_string_string_function_result_call(parsed.first_arg)?;
    validate_global_method_with_function_result(
        parsed.target_path,
        parsed.method_name,
        function_name,
    )?;
    Some((
        parsed.target_path.trim(),
        parsed.method_name.trim(),
        function_name.trim(),
        first,
        second,
        parsed.third,
        parsed.fourth,
        parsed.fifth,
    ))
}

struct GlobalMethodFunctionResultNumbers<'a> {
    target_path: &'a str,
    method_name: &'a str,
    first_arg: &'a str,
    third: f64,
    fourth: f64,
    fifth: f64,
}

fn parse_global_method_with_function_result_and_three_numbers(
    stmt: &str,
) -> Option<GlobalMethodFunctionResultNumbers<'_>> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let args = args.strip_suffix(')')?.trim();
    let parts = super::split_top_level_args(args)?;
    if parts.len() != 4 {
        return None;
    }
    let third = parts[1].parse::<f64>().ok()?;
    let fourth = parts[2].parse::<f64>().ok()?;
    let fifth = parts[3].parse::<f64>().ok()?;
    Some(GlobalMethodFunctionResultNumbers {
        target_path,
        method_name,
        first_arg: parts[0],
        third,
        fourth,
        fifth,
    })
}

fn parse_string_string_function_result_call(stmt: &str) -> Option<(&str, &str, &str)> {
    let (function_name, raw_first, raw_second) = parse_two_arg_function_call(stmt)?;
    let first = super::parse_single_string_literal(raw_first.trim())?;
    let second = super::parse_single_string_literal(raw_second.trim())?;
    Some((function_name, first, second))
}

fn parse_global_string_function_result_call(stmt: &str) -> Option<(&str, &str, &str)> {
    let (function_name, raw_first, raw_second) = parse_two_arg_function_call(stmt)?;
    let first_arg_path = raw_first.trim();
    let second = super::parse_single_string_literal(raw_second.trim())?;
    (is_fast_handler_path(first_arg_path) && first_arg_path.split('.').next() != Some("self"))
        .then_some((function_name, first_arg_path, second))
}

fn parse_two_arg_function_call(stmt: &str) -> Option<(&str, &str, &str)> {
    let (function_name, call_args) = stmt.split_once('(')?;
    let call_args = call_args.strip_suffix(')')?.trim();
    let call_args = super::split_top_level_args(call_args)?;
    if call_args.len() != 2 {
        return None;
    }
    Some((function_name, call_args[0], call_args[1]))
}

fn validate_global_method_with_function_result(
    target_path: &str,
    method_name: &str,
    function_name: &str,
) -> Option<()> {
    (is_fast_handler_path(target_path.trim())
        && is_fast_identifier(method_name.trim())
        && is_fast_handler_path(function_name.trim()))
    .then_some(())
}

type GlobalMethodGlobalStringFunctionResultNumbers<'a> =
    (&'a str, &'a str, &'a str, &'a str, &'a str, f64, f64, f64);

fn parse_inline_global_method_with_global_string_function_result_and_three_number_args(
    stmt: &str,
) -> Option<GlobalMethodGlobalStringFunctionResultNumbers<'_>> {
    let parsed = parse_global_method_with_function_result_and_three_numbers(stmt)?;
    let (function_name, first_arg_path, second) =
        parse_global_string_function_result_call(parsed.first_arg)?;
    validate_global_method_with_function_result(
        parsed.target_path,
        parsed.method_name,
        function_name,
    )?;
    Some((
        parsed.target_path.trim(),
        parsed.method_name.trim(),
        function_name.trim(),
        first_arg_path,
        second,
        parsed.third,
        parsed.fourth,
        parsed.fifth,
    ))
}

fn parse_inline_global_method_with_self_id_arg(stmt: &str) -> Option<(&str, &str)> {
    parse_inline_global_method_with_exact_args(stmt, "self:GetID()")
}

fn parse_inline_global_method_with_self_field_arg(stmt: &str) -> Option<(&str, &str, &str)> {
    let (target_path, remainder) = stmt.rsplit_once(':')?;
    let (method_name, args) = remainder.split_once('(')?;
    let field = args.strip_suffix(')')?.trim().strip_prefix("self.")?.trim();
    let target_path = target_path.trim();
    let method_name = method_name.trim();
    (is_fast_handler_path(target_path)
        && is_fast_identifier(method_name)
        && is_fast_identifier(field))
    .then_some((target_path, method_name, field))
}

fn parse_toggle_global_visibility(stmt: &str) -> Option<&str> {
    let remainder = stmt.trim().strip_prefix("if")?.trim_start();
    let remainder = remainder.strip_prefix('(')?.trim_start();
    let (condition, remainder) = remainder.split_once("then")?;
    let condition = condition.trim_end().strip_suffix(')')?.trim();
    let (target_path, method_name) = condition.trim().rsplit_once(':')?;
    if method_name.trim() != "IsShown()" {
        return None;
    }
    let (then_stmt, else_tail) = remainder.split_once("else")?;
    let else_stmt = else_tail.trim().strip_suffix("end")?.trim();
    let target_path = target_path.trim();
    let then_stmt = then_stmt
        .trim()
        .strip_suffix(';')
        .map(str::trim)
        .unwrap_or(then_stmt.trim());
    let else_stmt = else_stmt
        .trim()
        .strip_suffix(';')
        .map(str::trim)
        .unwrap_or(else_stmt);
    let hide_stmt = format!("{target_path}:Hide()");
    let show_stmt = format!("{target_path}:Show()");
    (is_fast_handler_path(target_path) && then_stmt == hide_stmt && else_stmt == show_stmt)
        .then_some(target_path)
}

fn parse_inline_named_global_method_with_global_arg(stmt: &str) -> Option<(&str, &str, &str)> {
    let remainder = stmt.strip_prefix("_G[self:GetName()..")?;
    let (raw_suffix, remainder) = remainder.split_once("]:")?;
    let suffix = super::parse_single_string_literal(raw_suffix.trim())?;
    let (method_name, args) = remainder.split_once('(')?;
    let arg_path = args.strip_suffix(')')?.trim();
    let method_name = method_name.trim();
    (is_fast_identifier(method_name) && is_fast_handler_path(arg_path)).then_some((
        suffix,
        method_name,
        arg_path,
    ))
}

fn parse_inline_global_method_then_assign(
    stmt: &str,
) -> Option<(&str, &str, &str, FastLiteralValue)> {
    let (first, second) = stmt.split_once(';')?;
    let (target_path, method_name) = parse_inline_global_method(first.trim())?;
    let FastHandlerRef::AssignLiteral { field, value } =
        super::parse_inline_assignment(second.trim())?
    else {
        return None;
    };
    Some((target_path, method_name, field, value))
}

#[cfg(test)]
mod tests {
    use super::{
        parse_inline_global_method_with_global_string_function_result_and_three_number_args,
        parse_inline_global_method_with_string_string_function_result_and_three_number_args,
    };

    #[test]
    fn parses_global_method_with_string_string_function_result_and_three_number_args() {
        let stmt = "GameTooltip:SetText(GetColoredText(\"name\", \"rank\"), 1, 0.5, 0)";

        let parsed =
            parse_inline_global_method_with_string_string_function_result_and_three_number_args(
                stmt,
            );

        assert_eq!(
            parsed,
            Some((
                "GameTooltip",
                "SetText",
                "GetColoredText",
                "name",
                "rank",
                1.0,
                0.5,
                0.0,
            ))
        );
    }

    #[test]
    fn parses_global_method_with_global_string_function_result_and_three_number_args() {
        let stmt = "GameTooltip:SetText(GetColoredText(Item.Name, \"rank\"), 1, 0.5, 0)";

        let parsed =
            parse_inline_global_method_with_global_string_function_result_and_three_number_args(
                stmt,
            );

        assert_eq!(
            parsed,
            Some((
                "GameTooltip",
                "SetText",
                "GetColoredText",
                "Item.Name",
                "rank",
                1.0,
                0.5,
                0.0,
            ))
        );
    }
}
