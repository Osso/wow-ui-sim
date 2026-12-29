//! `Frame:UnregisterEvent` (clean-room item 19 and answer 405).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const FIXTURE: &str = include_str!("fixtures/frame_unregister_unknown.lua");

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn unregister_unknown_preserves_known_event_delivery_and_strict_registration() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(FIXTURE)
        .expect("unknown-name rejection and known-event listener lifecycle");
}

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(script).expect("UnregisterEvent contract");
}

/// Retail, PTR, Forever and Mists VERIFIED; Era and Anniversary INFERRED.
#[test]
fn wrong_argument_raises_the_usage_text() {
    run(r#"
        local frame = CreateFrame('Frame')
        local usage = 'Usage: local registered = self:UnregisterEvent(eventName)'
        for _, call in ipairs({
            function() frame:UnregisterEvent() end,
            function() frame:UnregisterEvent({}) end,
        }) do
            local ok, message = pcall(call)
            assert(not ok and message:find(usage, 1, true), tostring(message))
        end
    "#);
}

/// All clients of this file: one call removes a callback and a registration of the same event.
#[test]
fn an_event_registered_both_ways_is_removed_by_one_call() {
    run(r#"
        local event, calls = 'ENCOUNTER_STATE_CHANGED', 0
        local frame = CreateFrame('Frame')
        local function count() calls = calls + 1 end
        frame:SetScript('OnEvent', count)
        frame:RegisterEvent(event)
        frame:RegisterEventCallback(event, count)
        A_Admin.FireEvent(event)
        assert(calls == 2, calls)
        assert(frame:UnregisterEvent(event) == true)
        A_Admin.FireEvent(event)
        assert(calls == 2, calls)
        assert(frame:UnregisterEvent(event) == false)
    "#);
}

/// Only these clients have a list of known events in the simulator.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod known_event_lists {
    use super::run;

    #[test]
    fn unknown_event_text_names_the_object_and_keeps_the_original_event() {
        run(r#"
            local function expectError(frame, label, event)
                local prefix = label .. ':UnregisterEvent(): '
                local expected = prefix .. prefix .. 'Attempt to unregister unknown event "' .. event .. '"'
                local ok, message = pcall(frame.UnregisterEvent, frame, event)
                assert(not ok and message == expected:sub(1, 199), tostring(message))
            end
            local named = CreateFrame('Frame', 'UnregisterSubject')
            expectError(named, 'UnregisterSubject', 'No_Such_Event')
            expectError(CreateFrame('Button'), 'Button', 'No_Such_Event')
            expectError(named, 'UnregisterSubject', ('x'):rep(300))
            debug.setobjecttaint(expectError, 'UnregisterAddon')
            expectError(named, 'UnregisterSubject', 'No_Such_Event')
        "#);
    }

    #[test]
    fn callback_only_events_are_known() {
        run(r#"
            local frame = CreateFrame('Frame')
            for _, event in ipairs({
                'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', 'COMBAT_LOG_APPLY_FILTER_SETTINGS',
                'COMBAT_LOG_REFILTER_ENTRIES', 'MINIMAP_PING', 'TOOLTIP_SHOW_ITEM_COMPARISON',
            }) do
                assert(frame:UnregisterEvent(event) == false, event)
                frame:RegisterEventCallback(event, function() end)
                assert(frame:UnregisterEvent(event) == true, event)
                assert(frame:UnregisterEvent(event) == false, event)
            end
        "#);
    }

    #[test]
    fn only_the_callbacks_of_this_frame_are_removed() {
        run(r#"
            local event = 'MINIMAP_PING'
            local calls = { frame = 0, other = 0, global = 0 }
            local frame, other = CreateFrame('Frame'), CreateFrame('Frame')
            frame:RegisterUnitEventCallback(event, function() calls.frame = calls.frame + 1 end, 'player')
            other:RegisterEventCallback(event, function() calls.other = calls.other + 1 end)
            RegisterEventCallback(event, function() calls.global = calls.global + 1 end)
            assert(frame:UnregisterEvent(event) == true)
            A_Admin.FireEvent(event, 'player', 0, 0)
            assert(calls.frame == 0 and calls.other == 1 and calls.global == 1)
        "#);
    }
}
