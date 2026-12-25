//! Clean-room item 59 (d): frame script registration of restricted events.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
    Refusals = 0
    local watcher = CreateFrame('Frame')
    watcher:RegisterEvent('ADDON_ACTION_FORBIDDEN')
    watcher:SetScript('OnEvent', function() Refusals = Refusals + 1 end)
    Subject = CreateFrame('Frame', 'RestrictedRegistrationSubject')
    function AsAddon(call)
        debug.setobjecttaint(call, 'RestrictedAddon')
        call()
    end
"#;

fn environment() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("bare environment");
    env.exec(SETUP).expect("setup");
    env
}

#[test]
fn secure_registration_stores_one_listener() {
    environment()
        .exec(
            r#"
            assert(Subject:RegisterEvent('COMBAT_LOG_EVENT') == true)
            assert(Subject:RegisterEvent('COMBAT_LOG_EVENT') == false)
            assert(Subject:IsEventRegistered('COMBAT_LOG_EVENT'))
            assert(Refusals == 0)
        "#,
        )
        .expect("secure RegisterEvent");
}

#[test]
fn tainted_caller_stores_no_listener() {
    environment()
        .exec(
            r#"
            AsAddon(function()
                assert(Subject:RegisterEvent('UNIT_PING_PIN_ADDED') == false)
                assert(Subject:RegisterUnitEvent('TUTORIAL_COMBAT_EVENT') == false)
            end)
            assert(not Subject:IsEventRegistered('UNIT_PING_PIN_ADDED'))
            assert(not Subject:IsEventRegistered('TUTORIAL_COMBAT_EVENT'))
            assert(Refusals == 2, Refusals)
        "#,
        )
        .expect("tainted registration");
}

#[test]
fn unit_form_does_not_know_restricted_callback_events() {
    environment()
        .exec(
            r#"
            local events = {
                'COMBAT_LOG_EVENT', 'COMBAT_LOG_EVENT_UNFILTERED',
                'COMBAT_LOG_APPLY_FILTER_SETTINGS', 'COMBAT_LOG_REFILTER_ENTRIES', 'MINIMAP_PING',
            }
            local function assertUnknown()
                for _, event in ipairs(events) do
                    local ok, err = pcall(Subject.RegisterUnitEvent, Subject, event, 'player')
                    assert(not ok and err:find('unknown event', 1, true), event)
                    assert(not Subject:IsEventRegistered(event), event)
                end
            end
            assertUnknown()
            AsAddon(assertUnknown)
            assert(Refusals == 0, Refusals)
        "#,
        )
        .expect("RegisterUnitEvent with a unit");
}

#[test]
fn script_hidden_events_are_unknown_to_register_event() {
    environment()
        .exec(
            r#"
            local function assertUnknown()
                for _, event in ipairs({
                    'COMBAT_LOG_APPLY_FILTER_SETTINGS', 'COMBAT_LOG_REFILTER_ENTRIES',
                    'MINIMAP_PING',
                }) do
                    local ok, err = pcall(Subject.RegisterEvent, Subject, event)
                    assert(not ok and err:find('unknown event', 1, true), event)
                end
            end
            assertUnknown()
            AsAddon(assertUnknown)
            assert(Refusals == 0, Refusals)
        "#,
        )
        .expect("RegisterEvent of callback-only events");
}
