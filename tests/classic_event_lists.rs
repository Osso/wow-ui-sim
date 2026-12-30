//! docs/specs/classic-event-lists.md
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::event::{Event, EventArg};
use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
    Subject = CreateFrame('Frame')
    function Refused(event)
        local ok, message = pcall(Subject.RegisterEvent, Subject, event)
        return not ok and message:find('Attempt to register unknown event "' .. event .. '"', 1, true) ~= nil
    end
"#;

fn environment() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("bare environment");
    env.exec(SETUP).expect("setup");
    env
}

#[test]
fn stock_registrations_are_accepted() {
    environment()
        .exec(
            r#"
            for _, event in ipairs({
                'PLAYER_LOGIN', 'KIOSK_SESSION_EXPIRED', 'KIOSK_SESSION_STARTED', 'KIOSK_HOUSING_RESET',
                'CHARACTER_LIST_UPDATE', 'SCREEN_FIRST_DISPLAYED', 'OPEN_STATUS_DIALOG', 'ACCOUNT_SAVE_RESULT',
            }) do
                assert(Subject:RegisterEvent(event) == true, event)
                assert(C_EventUtils.IsEventValid(event), event)
            end
        "#,
        )
        .expect("events of the client");
}

#[test]
fn mainline_and_callback_only_names_are_refused() {
    environment()
        .exec(
            r#"
            for _, event in ipairs({
                'ACCOUNT_MONEY', 'QUESTLINE_UPDATE', 'SUPER_TRACKING_CHANGED', 'WORLD_LOOT_OBJECT_INFO_UPDATED',
                'REVEAL_CAPTURE_TOGGLED', 'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_NAME', 'MINIMAP_PING',
                'COMBAT_LOG_APPLY_FILTER_SETTINGS', 'COMBAT_LOG_REFILTER_ENTRIES', 'TOOLTIP_SHOW_ITEM_COMPARISON',
            }) do
                assert(Refused(event), event)
                assert(not C_EventUtils.IsEventValid(event), event)
            end
            assert(not C_EventUtils.IsCallbackEvent('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_NAME'))
            assert(C_EventUtils.IsCallbackEvent('MINIMAP_PING'))
        "#,
        )
        .expect("names that the client does not register");
}

#[test]
fn combat_log_registration_reports_the_new_listener() {
    environment()
        .exec(
            r#"
            for _, event in ipairs({ 'COMBAT_LOG_EVENT', 'COMBAT_LOG_EVENT_UNFILTERED' }) do
                assert(Subject:RegisterEvent(event) == true, event)
                assert(Subject:RegisterEvent(event) == false, event)
                assert(Subject:IsEventRegistered(event), event)
            end
        "#,
        )
        .expect("the client restricts no event");
}

#[test]
fn a_queued_event_that_the_client_does_not_know_is_not_sent() {
    let env = environment();
    env.exec(
        r#"
        Seen = {}
        Subject:RegisterAllEvents()
        Subject:SetScript('OnEvent', function(_, event) Seen[event] = true end)
    "#,
    )
    .expect("listener");
    for name in ["QUESTLINE_UPDATE", "BAG_UPDATE"] {
        env.state().borrow_mut().events.push(Event {
            name: name.to_string(),
            args: vec![EventArg::Number(0.0)],
        });
    }
    env.process_timers().expect("delivery");
    env.exec("assert(Seen.BAG_UPDATE and not Seen.QUESTLINE_UPDATE)")
        .expect("only the known event");
}
