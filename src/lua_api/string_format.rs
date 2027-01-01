pub use sim_system::lua_api::string_format::patch_string_format;
#[cfg(all(test, modern_retail_api))]
mod tests {
    use super::patch_string_format;
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    const FORMAT_ARGUMENT_ERROR_PROBE: &str = r#"
            local ok, err = pcall(function() return string.format('%s') end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'format' (string expected, got no value)")

            ok, err = pcall(function() return string.format('%2$s', 'first') end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #3 to 'format' (string expected, got no value)")

            ok, err = pcall(function() return string.format('%s', false) end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'format' (string expected, got boolean)")

            ok, err = pcall(function() return string.format('%t', 'not numeric') end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'format' (number expected, got string)")

            local fmt = string.format
            ok, err = pcall(function() return fmt('%s') end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'fmt' (string expected, got no value)")

            ok, err = pcall(function() return string:format('%s') end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "calling 'format' on bad self (string expected, got table)")
        "#;

    #[test]
    fn patch_string_format_is_idempotent() {
        let env = WowLuaEnv::new().expect("env");
        {
            let loader = env.loader_env();
            let mut lua = loader.rilua_mut();
            patch_string_format(&mut lua).expect("second patch should succeed");
        }
        let matches_lowercase: bool = env
            .eval(
                r#"
                return string.format("%2$s %1$s %3$.1F", "first", "second", 3.25)
                    == string.format("%2$s %1$s %3$.1f", "first", "second", 3.25)
                "#,
            )
            .expect("patched format should still work");
        assert!(matches_lowercase);
    }

    #[test]
    fn format_preserves_literal_bytes() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            local bytes = string.char(255, 128)
            local fixed = string.format('%.1f', 2.5)
            assert(string.format(bytes .. ' %% %.1F ' .. bytes, 2.5)
                == bytes .. ' % ' .. fixed .. ' ' .. bytes)
            assert(string.format('é %% %1$d 雪', 7) == string.format('é %% %d 雪', 7))
        "#,
        )
        .expect("format must preserve literal bytes");
    }

    #[test]
    fn integer_conversions_return_zero_when_conversion_fails() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            assert(string.format('%d/%i/%d/%i', nil, 'not numeric', false)
                == '0/0/0/0')
            local ok, err = pcall(function() return string.format('%u', nil) end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'format' (number expected, got nil)")
        "#,
        )
        .expect("only %d and %i should replace conversion failures with zero");
    }

    #[test]
    fn signed_integer_formats_report_i32_overflow() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            assert(string.format('%d/%i', 2147483647, -2147483648)
                == '2147483647/-2147483648')

            local cases = {
                { '%d', 2147483648, '2147483648.000000' },
                { '%d', -2147483649, '-2147483649.000000' },
                { '%i', 2147483648, '2147483648.000000' },
                { '%i', -2147483649, '-2147483649.000000' },
            }
            for _, case in ipairs(cases) do
                local ok, err = pcall(function()
                    return string.format(case[1], case[2])
                end)
                assert(not ok, 'overflow must fail for ' .. case[1])
                assert(err == 'integer overflow attempting to store ' .. case[3], tostring(err))
            end
        "#,
        )
        .expect("%d and %i must reject values outside signed 32-bit range");
    }

    #[test]
    fn positional_formats_select_the_format_and_reset_the_cursor() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            assert(string.format('%0$s') == '%0$s')
            assert(string.format('%01$s', 'first') == 'first')
            assert(string.format('%3$s %1$s %s', 'one', 'two', 'three')
                == 'three one two')
        "#,
        )
        .expect("positional and sequential selectors should share a resettable cursor");
    }

    #[test]
    fn positional_prefixes_and_parser_errors_match_native_templates() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            local ok, err = pcall(function() return string.format('%001$s', 'first') end)
            assert(not ok and err == 'invalid format (width or precision too long)')
            ok, err = pcall(function() return string.format('%100$s', 'first') end)
            assert(not ok and err == 'invalid format (width or precision too long)')
            ok, err = pcall(function() return string.format('%123f', 1) end)
            assert(not ok and err == 'invalid format (width or precision too long)')
            ok, err = pcall(function() return string.format('%1.123f', 1) end)
            assert(not ok and err == 'invalid format (width or precision too long)')
            ok, err = pcall(function() return string.format('%z') end)
            assert(not ok and err == "invalid option in `format'")
            ok, err = pcall(function() return string.format('%a', 1) end)
            assert(not ok and err == "invalid option in `format'")
            ok, err = pcall(function() return string.format('%') end)
            assert(not ok and err == "invalid option in `format'")
        "#,
        )
        .expect("format parser errors should match the Retail templates");
    }

    #[test]
    fn format_argument_errors_use_caller_and_method_names() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(FORMAT_ARGUMENT_ERROR_PROBE)
            .expect("format type errors should use the caller and method context");
    }

    #[test]
    fn verified_format_extensions_map_and_ignore_quoted_width() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            assert(string.format('%08.2t', 12.5) == string.format('%08.2f', 12.5))
            assert(string.format('%20.3q', 'text') == string.format('%q', 'text'))
            assert(string.format('%q', 12) == string.format('%q', '12'))
        "#,
        )
        .expect("verified conversion mapping and quote conversion should match");
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn numeric_conversion_rejects_secret_marked_strings() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            local ok, err = pcall(function() return string.format('%t', secretwrap('12')) end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'format' (number expected, got string)")
        "#,
        )
        .expect("numeric conversion should reject a secret-marked string without reading it");
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn numeric_conversion_accepts_secret_numbers() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            local function assert_secret_format(format, value, expected)
                local result = string.format(format, secretwrap(value))
                assert(issecretvalue(result), format .. ' must keep secret input private')
                assert(secretunwrap(result) == expected, tostring(secretunwrap(result)))
            end

            assert_secret_format('%t', 12.5, string.format('%f', 12.5))
            assert_secret_format('%T', 0, string.format('%f', 0))
            assert_secret_format('%08.2F', -3.25, string.format('%08.2f', -3.25))
            assert_secret_format('%1$t', 7, string.format('%f', 7))
            assert_secret_format('%d', 30, '30')
            assert_secret_format('%.1f', 2.25, string.format('%.1f', 2.25))
            assert_secret_format('%x', 255, 'ff')
            assert_secret_format('%s', 30, '30')

            local ok, err = pcall(function() return string.format('%t') end)
            assert(not ok)
            assert(err:match('^.-:%d+: (.*)$') == "bad argument #2 to 'format' (number expected, got no value)")
        "#,
        )
        .expect("numeric conversion should format secret numbers into secret results");
    }

    #[test]
    fn host_format_errors_omit_function_name_without_a_debug_caller() {
        let env = WowLuaEnv::new().expect("env");
        // The compatibility global `format` has a Lua caller frame of its own.
        let rilua::Val::Function(format) = env.eval("return string.format").expect("formatter")
        else {
            panic!("string.format must be a function");
        };
        let loader = env.loader_env();
        let mut lua = loader.rilua_mut();
        let format = rilua::Function::from_gc_ref(format);
        let template = LuaApiMut::create_string(lua.state_mut(), b"%s");
        let error = lua
            .call_function(&format, &[template])
            .expect_err("missing format values should fail");
        assert_eq!(
            error.to_string(),
            "bad argument #2 (string expected, got no value)"
        );
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn secure_string_format_uses_retail_globalstring_templates() {
        let env = WowLuaEnv::new().expect("env");
        let (same_function, positional, plain): (bool, String, String) = env
            .eval(
                r#"
                local secure_format = rawget(rawget(__secureenv, "string"), "format")
                local positional = secure_format(
                    TEXT_MODE_A_STRING_1,
                    "source", "spell", "action", "destination", "value", "result",
                    "school", "power", "amount", "extra", "points"
                )
                local plain = secure_format(TEXT_MODE_A_STRING_TIMESTAMP, "time", "line")
                return rawequal(secure_format, string.format), positional, plain
                "#,
            )
            .expect("secure string.format should use the WoW wrapper");

        assert!(same_function);
        assert_eq!(
            positional,
            "source spell action destination value. result points"
        );
        assert_eq!(plain, "time> line");
    }
}
