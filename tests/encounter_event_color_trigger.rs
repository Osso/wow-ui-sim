//! EncounterEventColorTrigger publication and profile placement.
//!
//! The enum is declared by cached EncounterEventsSharedDocumentation.lua in
//! anniversary, era, mists, ptr, retail and wowforever, and is absent from the
//! wrath cache. Values: TextWarning=0, TimelineEvent=1, TimelineEventHighlight=2.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn encounter_event_color_trigger_matches_cached_declaration() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
                local values = Enum.EncounterEventColorTrigger
                if type(values) ~= "table" then
                    return "EncounterEventColorTrigger: expected table"
                end
                local expected = {
                    TextWarning = 0,
                    TimelineEvent = 1,
                    TimelineEventHighlight = 2,
                }
                local count = 0
                for name, value in pairs(values) do
                    count = count + 1
                    if expected[name] == nil or value ~= expected[name] then
                        return name .. ": unexpected value " .. tostring(value)
                    end
                end
                if count ~= 3 then
                    return "member count: expected 3, got " .. tostring(count)
                end
                local meta = Enum.EncounterEventColorTriggerMeta
                if type(meta) ~= "table" then
                    return "EncounterEventColorTriggerMeta: expected table"
                end
                if meta.MinValue ~= 0 or meta.MaxValue ~= 2 or meta.NumValues ~= 3 then
                    return "metadata mismatch"
                end
                return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "EncounterEventColorTrigger does not match the cached declaration: {result}"
    );
}

#[cfg(feature = "client-wrath")]
#[test]
fn encounter_event_color_trigger_absent_from_wrath_cache() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
                for _, name in ipairs({"EncounterEventColorTrigger",
                    "EncounterEventColorTriggerMeta"}) do
                    if rawget(Enum, name) ~= nil then
                        return "Enum." .. name .. " leaked into Wrath"
                    end
                end
                return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}
