#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

/// The pre-world screens apply the style at the next update, without a UI reload.
fn new_character_select_env() -> WowLuaEnv {
    let env = WowLuaEnv::new_for_screen(ScreenKind::CharacterSelect).unwrap();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    env
}

fn select_style(env: &WowLuaEnv, style: u8) {
    env.exec(&format!("SetCVar('InputDeviceInterfaceStyle', {style})"))
        .unwrap();
    env.fire_on_update(0.016).unwrap();
}

#[test]
fn forever_is_using_gamepad_reads_existing_style_not_capability_or_frame_flags() {
    let env = new_character_select_env();
    let other = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(IsUsingGamepad() == false)
        capabilityBefore = C_GamePad.IsEnabled()
        inputFrame = CreateFrame('Frame')
        inputFrame:EnableGamePadButton(true)
        inputFrame:EnableGamePadStick(true)
        assert(inputFrame:IsGamePadButtonEnabled())
        assert(inputFrame:IsGamePadStickEnabled())
        assert(IsUsingGamepad() == false)
        "#,
    )
    .unwrap();
    select_style(&env, 1);
    env.exec(
        r#"
        assert(IsUsingGamepad() == true)
        assert(C_GamePad.IsEnabled() == capabilityBefore)
        inputFrame:EnableGamePadButton(false)
        inputFrame:EnableGamePadStick(false)
        assert(IsUsingGamepad() == true)
        "#,
    )
    .unwrap();
    assert!(!other.eval::<bool>("return IsUsingGamepad()").unwrap());
    select_style(&env, 0);
    assert!(!env.eval::<bool>("return IsUsingGamepad()").unwrap());
}

#[test]
fn forever_is_using_gamepad_is_current_during_existing_transition_callbacks() {
    let env = new_character_select_env();
    load_input_util(&env);
    env.exec(
        r#"
        inputObservations = {}
        InputUtil.RegisterInterfaceTransitionCallback(function(new, old)
            table.insert(inputObservations, IsUsingGamepad())
            assert(IsUsingGamepad() == (new == Enum.InputDeviceInterfaceType.Gamepad))
        end)
        "#,
    )
    .unwrap();
    for style in [1, 0] {
        select_style(&env, style);
    }
    env.exec("assert(#inputObservations == 2); assert(inputObservations[1] == true); assert(inputObservations[2] == false)")
        .unwrap();
}

fn load_input_util(env: &WowLuaEnv) {
    let root = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    for file in ["Mainline/InputUtil.lua", "InputUtil.lua"] {
        let source = std::fs::read_to_string(root.join("Blizzard_SharedXML").join(file)).unwrap();
        env.exec(&source).unwrap();
    }
}

#[test]
fn forever_input_style_initializes_vendor_callbacks() {
    let env = WowLuaEnv::new().unwrap();
    load_input_util(&env);
    env.exec(
        r#"
        assert(C_InputInterfaceStyle.GetCurrentStyle() == Enum.InputDeviceInterfaceType.Mkb)
        assert(Enum.InputDeviceInterfaceType.Mkb == 0)
        assert(Enum.InputDeviceInterfaceType.Gamepad == 1)
        local subscriber = {}
        local initialized = 0
        InputUtil.RegisterForInterfaceTransitions(subscriber)
        InputUtil.RegisterMKBInit(subscriber, function() initialized = initialized + 1 end)
        assert(initialized == 1)
        assert(InputUtil.IsMKBUIEnabled())
        assert(not InputUtil.IsGamepadUIEnabled())
    "#,
    )
    .unwrap();
}

#[test]
fn forever_input_style_dispatches_vendor_transitions_and_isolates_environments() {
    let env = new_character_select_env();
    let other = WowLuaEnv::new().unwrap();
    load_input_util(&env);
    env.exec(
        r#"
        calls = {}
        local subscriber = {}
        InputUtil.RegisterForInterfaceTransitions(subscriber)
        InputUtil.RegisterMKBUninit(subscriber, function() table.insert(calls, 'leave') end)
        InputUtil.RegisterGamepadSetup(subscriber, function() table.insert(calls, 'setup') end)
        InputUtil.RegisterGamepadInit(subscriber, function() table.insert(calls, 'enter') end)
        InputUtil.RegisterInterfaceTransitionCallback(function(new, old)
            assert(new == 1 and old == 0)
            assert(C_InputInterfaceStyle.GetCurrentStyle() == new)
            table.insert(calls, 'payload')
        end)
    "#,
    )
    .unwrap();
    select_style(&env, 1);
    env.exec("assert(#calls == 4); local order = table.concat(calls, ','); assert(order == 'leave,setup,enter,payload' or order == 'payload,leave,setup,enter')").unwrap();
    assert_eq!(
        other
            .eval::<i32>("return C_InputInterfaceStyle.GetCurrentStyle()")
            .unwrap(),
        0
    );
    select_style(&env, 1);
    env.exec("assert(#calls == 4, 'the same style sends no transition')")
        .unwrap();
}

fn events_since(env: &WowLuaEnv, code: &str) -> Vec<String> {
    crate::common::event_log::take(env);
    env.exec(code).unwrap();
    crate::common::event_log::take(env)
}

fn env_in_world() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().in_world = true;
    crate::common::event_log::install(&env);
    env
}

fn style_and_reload_request(env: &WowLuaEnv) -> (i32, bool) {
    let style = env
        .eval("return C_InputInterfaceStyle.GetCurrentStyle()")
        .unwrap();
    (style, env.state().borrow().ui_reload_requested)
}

#[test]
fn a_changed_style_in_the_world_requests_a_reload_and_keeps_the_applied_style() {
    let env = env_in_world();
    let events = events_since(&env, "SetCVar('InputDeviceInterfaceStyle', 1)");
    assert_eq!(events, ["CVAR_UPDATE|InputDeviceInterfaceStyle|1"]);
    env.fire_on_update(0.016).unwrap();
    assert_eq!(style_and_reload_request(&env), (0, true));
}

#[test]
fn the_same_style_and_an_invalid_style_change_nothing() {
    let env = env_in_world();
    for value in ["0", "2", "'gamepad'"] {
        let code = format!("SetCVar('InputDeviceInterfaceStyle', {value})");
        assert_eq!(events_since(&env, &code), Vec::<String>::new(), "{value}");
        env.exec("assert(GetCVar('InputDeviceInterfaceStyle') == '0')")
            .unwrap();
    }
    assert_eq!(style_and_reload_request(&env), (0, false));
}

/// `GetCVar` in the handler of the report still gives the old value.
#[test]
fn addon_code_gets_a_report_instead_of_a_reload_and_a_later_reload_applies_the_style() {
    let mut env = env_in_world();
    env.exec(
        r#"
        ReportFrame = CreateFrame('Frame')
        ReportFrame:RegisterEvent('ADDON_ACTION_BLOCKED')
        ReportFrame:SetScript('OnEvent', function()
            ValueInReport = GetCVar('InputDeviceInterfaceStyle')
        end)
        "#,
    )
    .unwrap();
    let code = "debug.setstacktaint('StyleAddon'); C_CVar.SetCVar('InputDeviceInterfaceStyle', 1); debug.setstacktaint(nil)";
    assert_eq!(
        events_since(&env, code),
        [
            "ADDON_ACTION_BLOCKED|StyleAddon|SetCVar()",
            "CVAR_UPDATE|InputDeviceInterfaceStyle|1"
        ]
    );
    env.exec("assert(ValueInReport == '0' and GetCVar('InputDeviceInterfaceStyle') == '1')")
        .unwrap();
    assert_eq!(style_and_reload_request(&env), (0, false));

    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    assert_eq!(style_and_reload_request(&env), (1, false));
}

/// The report names the running function as the Lua debug data does.
#[test]
fn the_report_names_a_local_alias_and_not_a_call_through_pcall() {
    let env = env_in_world();
    for (call, name, value) in [
        (
            "local write = C_CVar.SetCVar; write('InputDeviceInterfaceStyle', 1)",
            "write()",
            1,
        ),
        (
            "pcall(C_CVar.SetCVar, 'InputDeviceInterfaceStyle', 0)",
            "UNKNOWN()",
            0,
        ),
    ] {
        let code = format!("debug.setstacktaint('StyleAddon'); {call}; debug.setstacktaint(nil)");
        assert_eq!(
            events_since(&env, &code),
            [
                format!("ADDON_ACTION_BLOCKED|StyleAddon|{name}"),
                format!("CVAR_UPDATE|InputDeviceInterfaceStyle|{value}"),
            ]
        );
    }
}

#[test]
fn a_write_back_to_the_old_value_requests_a_reload_again() {
    let env = env_in_world();
    env.exec("debug.setstacktaint('StyleAddon'); SetCVar('InputDeviceInterfaceStyle', 1); debug.setstacktaint(nil)")
        .unwrap();
    assert_eq!(style_and_reload_request(&env), (0, false));
    env.exec("SetCVar('InputDeviceInterfaceStyle', 0)").unwrap();
    assert_eq!(style_and_reload_request(&env), (0, true));
}

#[test]
fn the_character_screen_applies_the_style_at_the_next_update() {
    let env = new_character_select_env();
    crate::common::event_log::install(&env);
    env.exec("SetCVar('InputDeviceInterfaceStyle', 1)").unwrap();
    assert_eq!(style_and_reload_request(&env), (0, false));
    env.fire_on_update(0.016).unwrap();
    let events = crate::common::event_log::take(&env);
    assert!(
        events.contains(&"INPUT_DEVICE_INTERFACE_TRANSITION|1|0".to_string()),
        "{events:?}"
    );
    assert_eq!(style_and_reload_request(&env), (1, false));
}
