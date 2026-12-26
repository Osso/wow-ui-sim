//! Legacy timeline demo only. Encounter records belong to c_api.
const TIMELINE_DEMO_LUA: &str = r#"
if type(C_EncounterTimeline) ~= "table" then
    C_EncounterTimeline = {}
end

if rawget(C_EncounterTimeline, "IsFeatureAvailable") == nil then
    function C_EncounterTimeline.IsFeatureAvailable()
        return true
    end
end
if rawget(C_EncounterTimeline, "IsFeatureEnabled") == nil then
    function C_EncounterTimeline.IsFeatureEnabled()
        return true
    end
end
if rawget(C_EncounterTimeline, "GetEventList") == nil then
    function C_EncounterTimeline.GetEventList()
        return { 1 }
    end
end
if rawget(C_EncounterTimeline, "GetEventInfo") == nil then
    function C_EncounterTimeline.GetEventInfo(eventID)
        if eventID ~= 1 then
            return nil
        end
        return {
            spellID = 19750,
            spellName = "Flash of Light",
        }
    end
end
if rawget(C_EncounterTimeline, "GetEventTimer") == nil then
    function C_EncounterTimeline.GetEventTimer(eventID)
        if eventID ~= 1 then
            return nil
        end
        local timer = { remaining = 12.5 }
        function timer:GetRemainingDuration()
            return self.remaining
        end
        return timer
    end
end
if rawget(C_EncounterTimeline, "GetEventTrack") == nil then
    function C_EncounterTimeline.GetEventTrack(eventID)
        if eventID ~= 1 then
            return nil, nil
        end
        return Enum.EncounterTimelineTrack.Short, 1
    end
end
if rawget(C_EncounterTimeline, "HasActiveEvents") == nil then
    function C_EncounterTimeline.HasActiveEvents()
        return true
    end
end
if rawget(C_EncounterTimeline, "HasVisibleEvents") == nil then
    function C_EncounterTimeline.HasVisibleEvents()
        return true
    end
end
if rawget(C_EncounterTimeline, "AddEditModeEvents") == nil then
    function C_EncounterTimeline.AddEditModeEvents()
        return 30
    end
end
if rawget(C_EncounterTimeline, "CancelEditModeEvents") == nil then
    function C_EncounterTimeline.CancelEditModeEvents()
    end
end

"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(TIMELINE_DEMO_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn installs_legacy_timeline_demo() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let native = crate::c_api::c_encounter_events::native_rows().len();
        env.exec(&format!(
            r#"
            assert(C_EncounterTimeline.GetEventList()[1] == 1)
            assert(C_EncounterTimeline.GetEventInfo(1).spellName == "Flash of Light")
            assert(C_EncounterTimeline.GetEventTimer(1):GetRemainingDuration() == 12.5)
            local track,index = C_EncounterTimeline.GetEventTrack(1)
            assert(track == Enum.EncounterTimelineTrack.Short and index == 1)
            assert(#C_EncounterEvents.GetEventList() == {native}, 'no record from the demo')
        "#
        ))
        .unwrap();
    }
}
