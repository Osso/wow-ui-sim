pub use sim_system::lua_api::globals::real::utf8_case::register_all;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    fn eval(code: &str) -> String {
        WowLuaEnv::new()
            .expect("lua env should initialize")
            .eval(code)
            .expect("probe should run")
    }

    #[test]
    fn case_maps_latin1_and_cyrillic_like_the_client() {
        let result = eval(
            r#"
            local cases = {
                { string.upper("été"), "ÉTÉ" },
                { string.lower("ÀÉÖ"), "àéö" },
                { string.upper("привет"), "ПРИВЕТ" },
                { string.lower("Ё"), "ё" },
                { string.lower("×"), "÷" },
                { string.lower("a\233b"), "ab" },
                { string.upper("straße"), "STRAßE" },
                { string.upper("ÿ"), "ÿ" },
                { ("MiXeD 12"):lower(), "mixed 12" },
                { string.upper(12), "12" },
            }
            for i, case in ipairs(cases) do
                if case[1] ~= case[2] then return i .. ":" .. case[1] end
            end
            return "ok"
            "#,
        );
        assert_eq!(result, "ok");
    }

    #[test]
    fn rejects_non_string_arguments() {
        let result = eval(
            r#"
            local ok, err = pcall(string.upper, {})
            return tostring(ok) .. "|" .. tostring(err)
            "#,
        );
        assert_eq!(
            result,
            "false|bad argument #1 to 'upper' (string expected, got table)"
        );
    }
}
