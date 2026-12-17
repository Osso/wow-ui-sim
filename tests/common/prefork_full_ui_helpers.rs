use wow_ui_sim::lua_api::WowLuaEnv;

pub(crate) fn frame_is_shown(env: &WowLuaEnv, frame_name: &str) -> bool {
    let code = format!("return {frame_name} ~= nil and {frame_name}:IsShown() == true");
    env.eval::<bool>(&code).unwrap_or(false)
}

pub(crate) fn install_test_error_handler(env: &WowLuaEnv) {
    env.exec(
        r#"
        _G.__test_errors = {}
        seterrorhandler(function(msg)
            local trace = ""
            if type(debugstack) == "function" then
                trace = "\n" .. tostring(debugstack())
            end
            table.insert(_G.__test_errors, tostring(msg) .. trace)
        end)
        "#,
    )
    .expect("Failed to install test error handler");
}

pub(crate) fn drain_test_errors(env: &WowLuaEnv) -> Vec<String> {
    const SEP: char = '\u{1f}';
    let joined = env
        .eval::<String>(
            r#"
            local values = _G.__test_errors
            if type(values) ~= "table" then
                return ""
            end
            local parts = {}
            for i = 1, #values do
                parts[#parts + 1] = tostring(values[i])
            end
            _G.__test_errors = {}
            return table.concat(parts, string.char(31))
            "#,
        )
        .unwrap_or_default();
    if joined.is_empty() {
        return Vec::new();
    }
    joined.split(SEP).map(|entry| entry.to_string()).collect()
}
