#![cfg(feature = "client-ptr")]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn ptr_input_util_stays_in_the_mkb_style_and_initializes_matching_subscribers() {
    let ui = blizzard_ui_dir();
    let discovered = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    assert!(
        discovered
            .iter()
            .any(|(name, _)| name == "Blizzard_SharedXML")
    );
    let env = new_blizzard_addon_env(&ui);
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_SharedXML"], &[]);
    assert!(loaded.iter().any(|name| name == "Blizzard_SharedXML"));
    let listener_id = {
        let state = env.state().borrow();
        assert!(state.lua_errors.is_empty(), "{:?}", state.lua_errors);
        let listeners: Vec<_> = state
            .widgets
            .iter_ids()
            .filter(|&id| {
                state
                    .widgets
                    .get(id)
                    .unwrap()
                    .registered_events
                    .contains("INPUT_DEVICE_INTERFACE_TRANSITION")
            })
            .collect();
        // REVISIT: Assumed twice (normal + secure replay) per user decision 2026-10-25;
        // native count unproven (benlla-re 5875, Clank 5.0.3 audit game-engine acd869efa).
        // Re-check once Retail is decompiled.
        assert_eq!(
            listeners.len(),
            2,
            "original InputUtil listener must register"
        );
        listeners[0]
    };
    // The original listener is forbidden, so EnumerateFrames deliberately hides it.
    env.exec(&format!(
        "inputTransitionListener = debug.getregistry().__frame_refs[{listener_id}]"
    ))
    .unwrap();
    env.exec(
        r#"
        assert(inputTransitionListener:IsEventRegistered("INPUT_DEVICE_INTERFACE_TRANSITION"))
        assert(not inputTransitionListener:IsEventRegistered("PLAYER_LOGIN"))
        local unknown = "WOW_SIM_UNKNOWN_INPUT_INTERFACE_EVENT"
        assert(not pcall(inputTransitionListener.RegisterEvent, inputTransitionListener, unknown))
        assert(not inputTransitionListener:IsEventRegistered(unknown))
        local handler = inputTransitionListener:GetScript("OnEvent")
        assert(type(handler) == "function")
        local source = debug.getinfo(handler, "S").source:gsub("\\", "/")
        assert(source:find("Blizzard_SharedXML/InputUtil.lua", 1, true))
        "#,
    )
    .expect("original InputUtil top-level listener must retain its registration and handler");

    env.exec(
        r#"
        assert(InputUtil.GetCurrentInterfaceStyle() == Enum.InputDeviceInterfaceType.Mkb)
        assert(Enum.InputDeviceInterfaceType.Mkb == 0)
        assert(Enum.InputDeviceInterfaceType.Gamepad == 1)
        assert(InputUtil.IsMKBUIEnabled() and not InputUtil.IsGamepadUIEnabled())
        local subscriber = {}
        local calls = {}
        local function count(name) return function() calls[name] = (calls[name] or 0) + 1 end end
        InputUtil.RegisterForInterfaceTransitions(subscriber)
        InputUtil.RegisterMKBSetup(subscriber, count('mkbSetup'))
        InputUtil.RegisterMKBInit(subscriber, count('mkbInit'))
        InputUtil.RegisterGamepadSetup(subscriber, count('gamepadSetup'))
        InputUtil.RegisterGamepadInit(subscriber, count('gamepadInit'))
        assert(calls.mkbSetup == 1 and calls.mkbInit == 1)
        assert(calls.gamepadSetup == nil and calls.gamepadInit == nil)
        "#,
    )
    .unwrap();
}

/// The CVar list of PTR 12.1.7.71238 has no such CVar, so the stock UI has no gamepad style.
#[test]
fn ptr_has_no_interface_style_cvar() {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_SharedXML"], &[]);
    env.state()
        .borrow()
        .cvars
        .set_imported("InputDeviceInterfaceStyle", "1");
    env.exec(
        r#"
        assert(C_CVar.GetCVar('InputDeviceInterfaceStyle') == nil)
        assert(not InputUtil.IsGamepadUISupported())
        assert(C_InputInterfaceStyle.GetCurrentStyle() == Enum.InputDeviceInterfaceType.Mkb)
        "#,
    )
    .unwrap();
}
