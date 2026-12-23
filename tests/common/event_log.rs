//! Observe delivered events through a real frame listener.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Record every event delivered from now on.
pub fn install(env: &WowLuaEnv) {
    env.exec(
        r#"
        EventLog = {}
        local frame = CreateFrame('Frame')
        frame:RegisterAllEvents()
        frame:SetScript('OnEvent', function(_, event, ...)
            local parts = { event }
            for index = 1, select('#', ...) do
                parts[#parts + 1] = tostring((select(index, ...)))
            end
            EventLog[#EventLog + 1] = table.concat(parts, '|')
        end)
        "#,
    )
    .expect("install event listener");
}

/// The events delivered since the last call, in order, as `NAME|arg1|arg2`.
pub fn take(env: &WowLuaEnv) -> Vec<String> {
    let joined: String = env
        .eval("local out = table.concat(EventLog, '\\n'); EventLog = {}; return out")
        .expect("read event log");
    joined.lines().map(str::to_string).collect()
}
