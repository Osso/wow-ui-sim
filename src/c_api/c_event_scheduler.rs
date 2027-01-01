pub(crate) use sim_quests::c_api::c_event_scheduler::apply_bootstrap;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_quests::c_api::c_event_scheduler::register_admin;
#[cfg(all(test, any(feature = "client-retail", feature = "client-ptr")))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_seeded_events_and_reminders() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let expects_retail_display_info = crate::client_profile::ACTIVE.uses_retail_model();
        env.exec(if expects_retail_display_info {
            "rawset(_G, '__test_event_scheduler_retail_display_info', true)"
        } else {
            "rawset(_G, '__test_event_scheduler_retail_display_info', false)"
        })
        .expect("test profile marker should install");

        let result: String = env
            .eval(
                r#"
                local expect_retail_display_info =
                    rawget(_G, "__test_event_scheduler_retail_display_info") == true
                if #C_EventScheduler.GetOngoingEvents() ~= 2 then
                    return "bad_ongoing"
                end
                local ongoing = C_EventScheduler.GetOngoingEvents()
                local scheduled = C_EventScheduler.GetScheduledEvents()
                if #scheduled ~= 2 then
                    return "bad_scheduled"
                end
                for _, event in ipairs(ongoing) do
                    local display_info = event.displayInfo
                    if expect_retail_display_info then
                        if type(display_info) ~= "table"
                            or type(display_info.hideDescription) ~= "boolean"
                            or display_info.hideDescription ~= false
                            or type(display_info.hideTimeLeft) ~= "boolean"
                            or display_info.hideTimeLeft ~= false
                            or display_info.overrideAtlas ~= nil
                            or display_info.overrideTooltipWidgetSetID ~= nil then
                            return "bad_ongoing_display_info"
                        end
                    elseif next(display_info) ~= nil then
                        return "changed_nonretail_ongoing_display_info"
                    end
                end
                for _, event in ipairs(scheduled) do
                    local display_info = event.displayInfo
                    if expect_retail_display_info then
                        if type(display_info) ~= "table"
                            or type(display_info.hideDescription) ~= "boolean"
                            or display_info.hideDescription ~= false
                            or type(display_info.hideTimeLeft) ~= "boolean"
                            or display_info.hideTimeLeft ~= false
                            or display_info.overrideAtlas ~= nil
                            or display_info.overrideTooltipWidgetSetID ~= nil then
                            return "bad_scheduled_display_info"
                        end
                    elseif next(display_info) ~= nil then
                        return "changed_nonretail_scheduled_display_info"
                    end
                end
                if type(scheduled[1].eventID) ~= "number" or scheduled[1].eventID ~= 2001
                    or type(scheduled[2].eventID) ~= "number" or scheduled[2].eventID ~= 2002 then
                    return "bad_scheduled_event_ids"
                end
                local first_event_id = scheduled[1].eventID
                local second_event_id = scheduled[2].eventID
                C_EventScheduler.RequestEvents()
                local refreshed_scheduled = C_EventScheduler.GetScheduledEvents()
                if refreshed_scheduled[1].eventID ~= first_event_id
                    or refreshed_scheduled[2].eventID ~= second_event_id then
                    return "unstable_scheduled_event_ids"
                end
                local refreshed_display_info = refreshed_scheduled[1].displayInfo
                if expect_retail_display_info then
                    if type(refreshed_display_info) ~= "table"
                        or type(refreshed_display_info.hideDescription) ~= "boolean"
                        or refreshed_display_info.hideDescription ~= false
                        or type(refreshed_display_info.hideTimeLeft) ~= "boolean"
                        or refreshed_display_info.hideTimeLeft ~= false
                        or refreshed_display_info.overrideAtlas ~= nil
                        or refreshed_display_info.overrideTooltipWidgetSetID ~= nil then
                        return "unstable_scheduled_display_info"
                    end
                elseif next(refreshed_display_info) ~= nil then
                    return "changed_nonretail_refreshed_display_info"
                end
                if not C_EventScheduler.CanShowEvents() then
                    return "not_visible"
                end
                C_EventScheduler.SetReminder("warsong-gulch")
                if not C_EventScheduler.HasSavedReminders() then
                    return "missing_reminder"
                end
                C_EventScheduler.ClearReminder("warsong-gulch")
                if C_EventScheduler.HasSavedReminders() then
                    return "stale_reminder"
                end
                if C_EventScheduler.GetEventZoneName(1001) ~= "Warsong Gulch" then
                    return "bad_zone_name"
                end
                if C_EventScheduler.GetEventUiMapID(1004) == 0 then
                    return "bad_map_id"
                end
                return "ok"
                "#,
            )
            .expect("event scheduler probe should run");

        assert_eq!(result, "ok");
    }
}
