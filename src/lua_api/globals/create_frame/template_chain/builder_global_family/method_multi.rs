//! Multi-arg arms of the global-method family: 3+ value args past
//! `(target, method)`, including function-result forwarding and
//! self-method/self-method shapes.

use super::super::FastHandlerRef;
use super::super::load_template;
use crate::lua_api::methods::create_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn build_global_method_multi_arg_variants(
    state: &mut LuaState,
    handler_ref: &FastHandlerRef<'_>,
) -> LuaResult<Option<Val>> {
    if let Some(result) = try_build_global_method_string_arg_variants(state, handler_ref)? {
        return Ok(Some(result));
    }
    if let Some(result) = try_build_global_method_function_result_variants(state, handler_ref)? {
        return Ok(Some(result));
    }
    try_build_global_method_self_method_variant(state, handler_ref)
}

fn try_build_global_method_string_arg_variants(
    state: &mut LuaState,
    handler_ref: &FastHandlerRef<'_>,
) -> LuaResult<Option<Val>> {
    match handler_ref {
        FastHandlerRef::GlobalMethodWithSelfStringNumberNumberArgs {
            target_path,
            method_name,
            first,
            second,
            third,
        } => build_global_method_with_self_string_number_number_handler(
            state,
            target_path,
            method_name,
            first,
            *second,
            *third,
        )
        .map(Some),
        _ => Ok(None),
    }
}

fn try_build_global_method_function_result_variants(
    state: &mut LuaState,
    handler_ref: &FastHandlerRef<'_>,
) -> LuaResult<Option<Val>> {
    let Some(variant) = function_result_variant(handler_ref) else {
        return Ok(None);
    };
    build_function_result_variant(state, variant)
}

fn function_result_variant<'a>(
    handler_ref: &'a FastHandlerRef<'a>,
) -> Option<FunctionResultVariant<'a>> {
    string_function_result_variant(handler_ref)
        .or_else(|| global_function_result_variant(handler_ref))
}

fn string_function_result_variant<'a>(
    handler_ref: &'a FastHandlerRef<'a>,
) -> Option<FunctionResultVariant<'a>> {
    let FastHandlerRef::GlobalMethodWithStringStringFunctionResultAndThreeNumberArgs {
        target_path,
        method_name,
        function_name,
        first,
        second,
        third,
        fourth,
        fifth,
    } = handler_ref
    else {
        return None;
    };
    Some(FunctionResultVariant::new(
        target_path,
        method_name,
        function_name,
        FunctionResultFirstArg::Literal(first),
        second,
        function_result_numbers(third, fourth, fifth),
    ))
}

fn global_function_result_variant<'a>(
    handler_ref: &'a FastHandlerRef<'a>,
) -> Option<FunctionResultVariant<'a>> {
    let FastHandlerRef::GlobalMethodWithGlobalStringFunctionResultAndThreeNumberArgs {
        target_path,
        method_name,
        function_name,
        first_arg_path,
        second,
        third,
        fourth,
        fifth,
    } = handler_ref
    else {
        return None;
    };
    Some(FunctionResultVariant::new(
        target_path,
        method_name,
        function_name,
        FunctionResultFirstArg::Global(first_arg_path),
        second,
        function_result_numbers(third, fourth, fifth),
    ))
}

fn function_result_numbers(third: &f64, fourth: &f64, fifth: &f64) -> (f64, f64, f64) {
    (*third, *fourth, *fifth)
}

struct FunctionResultVariant<'a> {
    target_path: &'a str,
    method_name: &'a str,
    function_name: &'a str,
    first_arg: FunctionResultFirstArg<'a>,
    second: &'a str,
    numbers: (f64, f64, f64),
}

impl<'a> FunctionResultVariant<'a> {
    fn new(
        target_path: &'a str,
        method_name: &'a str,
        function_name: &'a str,
        first_arg: FunctionResultFirstArg<'a>,
        second: &'a str,
        numbers: (f64, f64, f64),
    ) -> Self {
        Self {
            target_path,
            method_name,
            function_name,
            first_arg,
            second,
            numbers,
        }
    }
}

enum FunctionResultFirstArg<'a> {
    Literal(&'a str),
    Global(&'a str),
}

fn build_function_result_variant(
    state: &mut LuaState,
    variant: FunctionResultVariant<'_>,
) -> LuaResult<Option<Val>> {
    let FunctionResultVariant {
        target_path,
        method_name,
        function_name,
        first_arg,
        second,
        numbers: (third, fourth, fifth),
    } = variant;
    let first = format_function_result_first_arg(first_arg);
    let second = crate::loader::helpers::escape_lua_string(second);
    let source = format!(
        r#"return function(self, ...)
            return {target_path}:{method_name}({function_name}({first}, "{second}"), {third}, {fourth}, {fifth})
        end"#
    );
    let builder = load_template(
        state,
        &source,
        "template-global-method-late-bound-function-result",
    )?;
    crate::lua_api::methods::call_function_state(state, Val::Function(builder.gc_ref()), &[])
        .map(Some)
}

fn format_function_result_first_arg(first_arg: FunctionResultFirstArg<'_>) -> String {
    match first_arg {
        FunctionResultFirstArg::Literal(value) => {
            format!("\"{}\"", crate::loader::helpers::escape_lua_string(value))
        }
        FunctionResultFirstArg::Global(path) => path.to_string(),
    }
}

fn try_build_global_method_self_method_variant(
    state: &mut LuaState,
    handler_ref: &FastHandlerRef<'_>,
) -> LuaResult<Option<Val>> {
    match handler_ref {
        FastHandlerRef::GlobalMethodWithGlobalSelfMethodSelfMethodBoolArgs {
            target_path,
            method_name,
            first_arg_path,
            second_self_method,
            third_self_method,
            fourth,
        } => build_global_method_with_global_self_method_self_method_bool_args_handler(
            state,
            target_path,
            method_name,
            first_arg_path,
            second_self_method,
            third_self_method,
            *fourth,
        )
        .map(Some),
        _ => Ok(None),
    }
}

fn build_global_method_with_self_string_number_number_handler(
    state: &mut LuaState,
    target_path: &str,
    method_name: &str,
    first: &str,
    second: f64,
    third: f64,
) -> LuaResult<Val> {
    let first = create_string(state, first);
    super::call_global_method_builder(
        state,
        target_path,
        method_name,
        r#"
            local target_ref, method_name, first, second, third = ...
            return function(self, ...)
                local target = target_ref
                if type(target) == "string" then
                    local env = getfenv(0) or _G
                    for segment in string.gmatch(target, "[^%.]+") do
                        env = env and env[segment]
                    end
                    target = env
                end
                if not target then
                    return
                end
                return target[method_name](target, self, first, second, third)
            end
        "#,
        "template-global-method-self-string-number-number-handler",
        &[first, Val::Num(second), Val::Num(third)],
    )
}

fn build_global_method_with_global_self_method_self_method_bool_args_handler(
    state: &mut LuaState,
    target_path: &str,
    method_name: &str,
    first_arg_path: &str,
    second_self_method: &str,
    third_self_method: &str,
    fourth: bool,
) -> LuaResult<Val> {
    let method_args = build_global_self_method_bool_args(
        state,
        target_path,
        method_name,
        first_arg_path,
        second_self_method,
        third_self_method,
        fourth,
    );
    let builder = load_template(
        state,
        global_self_method_bool_template(),
        "template-global-method-global-self-method-self-method-bool-args",
    )?;
    crate::lua_api::methods::call_function_state(
        state,
        Val::Function(builder.gc_ref()),
        &method_args,
    )
}

fn build_global_self_method_bool_args(
    state: &mut LuaState,
    target_path: &str,
    method_name: &str,
    first_arg_path: &str,
    second_self_method: &str,
    third_self_method: &str,
    fourth: bool,
) -> [Val; 6] {
    [
        create_string(state, target_path),
        create_string(state, method_name),
        create_string(state, first_arg_path),
        create_string(state, second_self_method),
        create_string(state, third_self_method),
        Val::Bool(fourth),
    ]
}

fn global_self_method_bool_template() -> &'static str {
    r#"
        local target_path, method_name, first_path, second_method, third_method, fourth = ...
        local function resolve_global(path)
            local value = _G
            for segment in string.gmatch(path, "[^%.]+") do
                value = value and value[segment]
            end
            return value
        end
        return function(self, ...)
            local target = resolve_global(target_path)
            if not target then
                return
            end
            return target[method_name](
                target,
                resolve_global(first_path),
                self[second_method](self),
                self[third_method](self),
                fourth
            )
        end
    "#
}
