//! Observe delivered events through a real frame listener.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Record every event delivered from now on. A second call only empties the log.
pub fn install(env: &WowLuaEnv) {
    env.exec(
        r#"
        EventLog = {}
        if EventLogFrame then return end
        EventLogFrame = CreateFrame('Frame')
        local frame = EventLogFrame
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

/// Run one timer pass, then count the `name` events since the last [`take`].
pub fn count_after_pass(env: &WowLuaEnv, name: &str) -> usize {
    env.process_timers().expect("run timer pass");
    env.eval::<i32>(&format!(
        "local n = 0; for _, line in ipairs(EventLog) do \
         if (line .. '|'):sub(1, {}) == '{name}|' then n = n + 1 end end; return n",
        name.len() + 1
    ))
    .expect("count events") as usize
}
