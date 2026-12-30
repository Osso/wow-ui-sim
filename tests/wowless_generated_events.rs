//! Regression coverage for the wowless events fixture semantics.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const REGISTERABLE_EVENT: &str = "PET_ORDER_MOVE_TO_PENDING_CHANGED";
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const NON_REGISTERABLE_EVENT: &str = "HOUSING_DECOR_ROOM_CHANGED";

#[cfg(feature = "client-wowforever")]
const REGISTERABLE_EVENT: &str = "HOUSING_BLUEPRINT_RENAME_SUCCESS";
#[cfg(feature = "client-wowforever")]
const NON_REGISTERABLE_EVENT: &str = "PRODUCT_CHOICE_UPDATE";

#[test]
fn wowless_event_fixture_semantics() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    let script = format!(
        r#"
        local frame = CreateFrame('Frame')
        local nop = function() end
        local registerable = "{registerable}"
        local nonregisterable = "{nonregisterable}"

        local ok, result = pcall(frame.RegisterEvent, frame, registerable)
        assert(ok and result == true, tostring(result))
        ok, result = pcall(frame.UnregisterEvent, frame, registerable)
        assert(ok and result == true, tostring(result))

        -- Clean-room item 59 (d): a secure caller passes. The wowless expectation
        -- `not restricted` (addon/Wowless/generated.lua) is for its tainted caller.
        local restricted = "UNIT_PING_PIN_ADDED"
        ok, result = pcall(frame.RegisterEvent, frame, restricted)
        assert(ok and result == true, tostring(result))
        ok, result = pcall(frame.UnregisterEvent, frame, restricted)
        assert(ok and result == true, tostring(result))
        local function addon_registration()
            ok, result = pcall(frame.RegisterEvent, frame, restricted)
            assert(ok and result == false, tostring(result))
            assert(not frame:IsEventRegistered(restricted))
            ok, result = pcall(frame.UnregisterEvent, frame, restricted)
            assert(ok and result == false, tostring(result))
        end
        debug.setobjecttaint(addon_registration, 'Wowless')
        addon_registration()

        local register_error = 'Frame:RegisterEvent(): Frame:RegisterEvent(): Attempt to register unknown event "' .. nonregisterable .. '"'
        ok, result = pcall(frame.RegisterEvent, frame, nonregisterable)
        assert(not ok and result == register_error, tostring(result))
        local unregister_error = 'Frame:UnregisterEvent(): Frame:UnregisterEvent(): Attempt to unregister unknown event "' .. nonregisterable .. '"'
        ok, result = pcall(frame.UnregisterEvent, frame, nonregisterable)
        assert(not ok and result == unregister_error, tostring(result))

        -- The second and third names are events of other clients only.
        for _, unknown in ipairs({{"WOW_UI_SIM_UNREGISTER_UNKNOWN_POLICY_TEST", "GLYPH_ADDED", "GLYPH_REMOVED"}}) do
            local unknown_error = 'Frame:UnregisterEvent(): Frame:UnregisterEvent(): Attempt to unregister unknown event "' .. unknown .. '"'
            ok, result = pcall(frame.UnregisterEvent, frame, unknown)
            assert(not ok and result == unknown_error, tostring(result))
            assert(not pcall(frame.RegisterEvent, frame, unknown), unknown)
        end

        -- VERIFIED (clean-room 293, Retail and PTR): the same results on both clients.
        local callback_event = "ENCOUNTER_STATE_CHANGED"
        ok, result = pcall(frame.RegisterEventCallback, frame, callback_event, nop)
        assert(ok and result == true, tostring(result))
        ok, result = pcall(frame.UnregisterEvent, frame, callback_event)
        assert(ok and result == true, tostring(result))

        ok, result = pcall(_G.RegisterEventCallback, callback_event, nop)
        assert(ok and result == true, tostring(result))
        ok, result = pcall(_G.UnregisterEventCallback, callback_event, nop)
        assert(ok and result == true, tostring(result))

        local restricted_callback = "MINIMAP_PING"
        ok, result = pcall(frame.RegisterEventCallback, frame, restricted_callback, nop)
        assert(ok and result == true, tostring(result))
        ok, result = pcall(_G.RegisterEventCallback, restricted_callback, nop)
        assert(ok and result == true, tostring(result))
        ok, result = pcall(_G.UnregisterEventCallback, restricted_callback, nop)
        assert(ok and result == true, tostring(result))

        local callback_error = 'Frame:RegisterEventCallback(): Attempt to register unknown event "' .. nonregisterable .. '"'
        ok, result = pcall(frame.RegisterEventCallback, frame, nonregisterable, nop)
        assert(not ok and result == callback_error, tostring(result))

        for _, runtime_event in ipairs({{
            "EXTERNAL_EVENT_LAUNCH_URL_FAILED",
            "SECURE_TRANSFER_CONFIRM_HOUSING_PURCHASE",
        }}) do
            ok, result = pcall(frame.RegisterEvent, frame, runtime_event)
            assert(ok and result == true, runtime_event .. ': ' .. tostring(result))
            ok, result = pcall(frame.UnregisterEvent, frame, runtime_event)
            assert(ok and result == true, runtime_event .. ': ' .. tostring(result))
        end
        "#,
        registerable = REGISTERABLE_EVENT,
        nonregisterable = NON_REGISTERABLE_EVENT
    );
    env.exec(&script).expect("event fixture semantics");
}

/// Clean-room 413: the letter case has no effect; a callback-only name is not valid.
#[test]
fn is_event_valid_knows_the_frame_events_only() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        local valid = C_EventUtils.IsEventValid
        for _, name in ipairs({
            "PLAYER_LOGIN", "player_login", "COMBAT_LOG_EVENT", "COMBAT_LOG_EVENT_UNFILTERED",
            "ENCOUNTER_STATE_CHANGED",
        }) do
            assert(valid(name) == true, name)
        end
        for _, name in ipairs({
            "CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX", "COMBAT_LOG_APPLY_FILTER_SETTINGS",
            "COMBAT_LOG_REFILTER_ENTRIES", "TOOLTIP_SHOW_ITEM_COMPARISON", "MINIMAP_PING",
            "GLYPH_ADDED", "NO_SUCH_EVENT",
        }) do
            assert(valid(name) == false, name)
        end
        "#,
    )
    .unwrap();
}

/// Retail documents these two names; Forever does not have them.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_does_not_know_two_retail_events() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        for _, name in ipairs({"PET_SPELL_POWER_UPDATE", "VIEWED_TRANSMOG_OUTFIT_SLOT_WEAPON_OPTION_CHANGED"}) do
            assert(not pcall(frame.RegisterEvent, frame, name), name)
        end
        "#,
    )
    .unwrap();
}
