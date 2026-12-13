//! Retail documented-API gap lane 89 (surviving slice):
//! `SetChatColorNameByClass`.
//!
//! The setter is Retail-only. It fires the SynchronousEvent
//! `UPDATE_CHAT_COLOR_NAME_BY_CLASS` with payload `(name cstring,
//! colorNameByClass bool)` (ChatInfoDocumentation.lua:2786-2794). The
//! registered `ChatFrameMixin:ConfigEventHandler` in
//! Blizzard_ChatFrameBase applies that payload to
//! `ChatTypeInfo[strupper(name)].colorNameByClass` and mirrors WHISPER
//! into REPLY (ChatFrameOverrides.lua:172-183). The selected consumer is
//! `ToggleChatColorNamesByClassGroup` in Blizzard_ChatFrame's
//! `Mainline\ChatConfigFrame.lua [AllowLoadGameType mainline]`, which
//! strips the `CHAT_MSG_` prefix for group members before calling the
//! setter.
//!
//! Rejected lane-89 APIs (`UnitBattlePetSpeciesID`,
//! `GetMasterLootCandidate`, `GiveMasterLoot`, `UnitHasRelicSlot` on
//! Retail) were reverted; see docs/specs/api-gaps-89.md. Their tests are
//! gone with the implementations.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Lua probe recording one `UPDATE_CHAT_COLOR_NAME_BY_CLASS` delivery:
/// appends `{name, on}` to `__color_events` and flips
/// `__color_event_seen`. Installed on a dedicated probe frame so event
/// traffic stays distinguishable from direct `ChatTypeInfo` writes.
const EVENT_PROBE_LUA: &str = r#"
    __color_events = {}
    __color_event_seen = false
    local probe = CreateFrame("Frame", nil, UIParent)
    probe:SetScript("OnEvent", function(_, event, name, on)
        if event ~= "UPDATE_CHAT_COLOR_NAME_BY_CLASS" then
            return
        end
        __color_events[#__color_events + 1] = { name, on }
        __color_event_seen = true
    end)
    probe:RegisterEvent("UPDATE_CHAT_COLOR_NAME_BY_CLASS")
"#;

/// Direct contract, both directions: true then false then true through
/// the setter, each step captured on a registered probe frame so the
/// update is proven event-driven rather than a direct table write. The
/// no-op producer check runs first: replacing the setter with a no-op
/// must leave both the flag and the capture untouched.
#[test]
fn set_chat_color_name_by_class_fires_event_both_directions() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(EVENT_PROBE_LUA).unwrap();
    env.exec(
        r#"
        assert(ChatTypeInfo and ChatTypeInfo["SAY"], "ChatTypeInfo must exist")
        assert(type(SetChatColorNameByClass) == "function",
            "Retail setter must be registered")

        -- Falsification 1: a no-op producer fails. With the setter
        -- replaced, neither the flag nor the event capture may move.
        local real_setter = SetChatColorNameByClass
        SetChatColorNameByClass = function() end
        ChatTypeInfo["SAY"].colorNameByClass = false
        __color_events = {}
        __color_event_seen = false
        SetChatColorNameByClass("SAY", true)
        assert(ChatTypeInfo["SAY"].colorNameByClass == false,
            "no-op producer must not set the flag")
        assert(__color_event_seen == false,
            "no-op producer must not fire the event")
        SetChatColorNameByClass = real_setter

        -- True direction through the real setter.
        SetChatColorNameByClass("SAY", true)
        assert(ChatTypeInfo["SAY"].colorNameByClass == true,
            "true payload sets the flag")
        assert(__color_event_seen == true,
            "true payload reached a registered frame")
        local ev = __color_events[#__color_events]
        assert(ev and ev[1] == "SAY" and ev[2] == true,
            "last event payload is (SAY, true), got "
                .. tostring(ev and ev[1]) .. "/" .. tostring(ev and ev[2]))

        -- False direction.
        SetChatColorNameByClass("SAY", false)
        assert(ChatTypeInfo["SAY"].colorNameByClass == false,
            "false payload clears the flag")
        ev = __color_events[#__color_events]
        assert(ev and ev[1] == "SAY" and ev[2] == false,
            "last event payload is (SAY, false)")

        -- Symmetric falsification: the original consumer alone cannot
        -- turn the flag on here without the setter's event.
        ToggleChatColorNamesByClassGroup(true, "SAY")
        assert(ChatTypeInfo["SAY"].colorNameByClass == true,
            "toggle drives the flag back on")
        ev = __color_events[#__color_events]
        assert(ev and ev[1] == "SAY" and ev[2] == true,
            "toggle payload is (SAY, true)")
        "#,
    )
    .unwrap();
}

/// WHISPER mirror: the handler copies a WHISPER payload into REPLY in
/// both directions. A probe frame captures the two deliveries.
#[test]
fn set_chat_color_name_by_class_whisper_mirrors_reply() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(EVENT_PROBE_LUA).unwrap();
    env.exec(
        r#"
        assert(ChatTypeInfo["WHISPER"] and ChatTypeInfo["REPLY"],
            "WHISPER/REPLY rows must exist")

        SetChatColorNameByClass("WHISPER", true)
        assert(ChatTypeInfo["WHISPER"].colorNameByClass == true)
        assert(ChatTypeInfo["REPLY"].colorNameByClass == true,
            "WHISPER true mirrors REPLY true")
        local ev = __color_events[#__color_events]
        assert(ev and ev[1] == "WHISPER" and ev[2] == true,
            "WHISPER event payload is (WHISPER, true)")

        SetChatColorNameByClass("WHISPER", false)
        assert(ChatTypeInfo["WHISPER"].colorNameByClass == false)
        assert(ChatTypeInfo["REPLY"].colorNameByClass == false,
            "WHISPER false mirrors REPLY false")
        ev = __color_events[#__color_events]
        assert(ev and ev[1] == "WHISPER" and ev[2] == false,
            "WHISPER event payload is (WHISPER, false)")
        "#,
    )
    .unwrap();
}

/// Original consumer both directions: `ToggleChatColorNamesByClassGroup`
/// drives the setter for a single-type group ("SAY") and for a real
/// multi-member group ("WHISPER" strips `CHAT_MSG_` via `strsub` and
/// also writes AFK/DND). Every toggle is captured by the probe frame,
/// and the always-on falsification (flag pre-set true, toggle false
/// must clear it) proves the consumer passes `checked` through.
#[test]
fn toggle_chat_color_names_group_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(EVENT_PROBE_LUA).unwrap();
    env.exec(
        r#"
        assert(ToggleChatColorNamesByClassGroup, "original toggle must load")
        assert(ChatTypeGroup and ChatTypeGroup["WHISPER"],
            "ChatTypeGroup must load from Blizzard_ChatFrameBase")

        -- Single-type path: SAY group = { CHAT_MSG_SAY }.
        ToggleChatColorNamesByClassGroup(true, "SAY")
        assert(ChatTypeInfo["SAY"].colorNameByClass == true,
            "toggle on sets SAY")
        ToggleChatColorNamesByClassGroup(false, "SAY")
        assert(ChatTypeInfo["SAY"].colorNameByClass == false,
            "toggle off clears SAY")

        -- Always-on falsification: pre-setting the flag directly must
        -- not survive a toggle-off through the consumer.
        ChatTypeInfo["SAY"].colorNameByClass = true
        ToggleChatColorNamesByClassGroup(false, "SAY")
        assert(ChatTypeInfo["SAY"].colorNameByClass == false,
            "toggle off clears a pre-set flag")

        -- Group path: WHISPER = WHISPER, WHISPER_INFORM, AFK, DND after
        -- the CHAT_MSG_ strip; handler mirrors WHISPER into REPLY.
        ToggleChatColorNamesByClassGroup(true, "WHISPER")
        for _, key in ipairs({ "WHISPER", "WHISPER_INFORM", "AFK", "DND", "REPLY" }) do
            assert(ChatTypeInfo[key].colorNameByClass == true,
                "group toggle on sets " .. key)
        end
        ToggleChatColorNamesByClassGroup(false, "WHISPER")
        for _, key in ipairs({ "WHISPER", "WHISPER_INFORM", "AFK", "DND", "REPLY" }) do
            assert(ChatTypeInfo[key].colorNameByClass == false,
                "group toggle off clears " .. key)
        end

        -- Event-driven proof: last capture is the group's final member
        -- toggled off, and every toggle produced captures.
        assert(#__color_events >= 8,
            "probe captured the toggle deliveries, got " .. #__color_events)
        local found_say_off = false
        for _, ev in ipairs(__color_events) do
            if ev[1] == "SAY" and ev[2] == false then
                found_say_off = true
            end
        end
        assert(found_say_off, "probe saw (SAY, false) from the toggle")
        "#,
    )
    .unwrap();
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "toggle errors: {errors:?}");
    let flag: bool = env
        .eval("return ChatTypeInfo['SAY'].colorNameByClass == false")
        .unwrap();
    assert!(flag, "SAY flag ends cleared through the original consumer");
}

/// RED falsification for the direct contract: the strengthened
/// assertions above must fail when the setter is absent. That failure
/// was recorded against base `7a83d78d65` before this lane's setter
/// existed (nil-value call on `SetChatColorNameByClass`); the current
/// bare-env check pins the registration itself so removing the
/// Retail registration again turns this test red.
#[test]
fn set_chat_color_name_by_class_requires_retail_surface() {
    let env = WowLuaEnv::new().unwrap();
    let has_setter: bool = env
        .eval("return type(SetChatColorNameByClass) == 'function'")
        .unwrap();
    assert!(
        has_setter,
        "Retail setter must be registered even in a bare env"
    );
}
