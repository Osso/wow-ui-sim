use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

#[cfg(not(feature = "client-wrath"))]
const BLOCKED_ACTION_OBSERVER: &str = r#"
        function __test_register_blocked_action_observer(callback)
            if type(GameEvent) == 'table'
                and type(GameEvent.HandleActionBlocked) == 'function' then
                hooksecurefunc(GameEvent, 'HandleActionBlocked', function(_, event, owner)
                    if event == 'ADDON_ACTION_BLOCKED' then callback(owner) end
                end)
                return
            end

            local pending_owner
            local on_event = assert(UIParent:GetScript('OnEvent'), 'UIParent OnEvent must exist')
            UIParent:SetScript('OnEvent', function(self, event, ...)
                if event == 'ADDON_ACTION_BLOCKED' then
                    pending_owner = select(1, ...)
                end
                return on_event(self, event, ...)
            end)
            hooksecurefunc('DisplayInterfaceActionBlockedMessage', function()
                local owner = pending_owner
                pending_owner = nil
                if owner then callback(owner) end
            end)
        end
"#;

/// Wrath has no `DisplayInterfaceActionBlockedMessage`: `UIParent_OnEvent` writes the
/// chat message itself, once per session (FrameXML/UIParent.lua:781-786).
#[cfg(feature = "client-wrath")]
const BLOCKED_ACTION_OBSERVER: &str = r#"
        function __test_register_blocked_action_observer(callback)
            INTERFACE_ACTION_BLOCKED_SHOWN = nil
            assert(type(INTERFACE_ACTION_BLOCKED) == 'string', 'blocked message text must exist')
            local on_event = assert(UIParent:GetScript('OnEvent'), 'UIParent OnEvent must exist')
            local owner
            hooksecurefunc(DEFAULT_CHAT_FRAME, 'AddMessage', function(_, message)
                if owner and message == INTERFACE_ACTION_BLOCKED then callback(owner) end
            end)
            UIParent:SetScript('OnEvent', function(self, event, ...)
                owner = event == 'ADDON_ACTION_BLOCKED' and ... or nil
                on_event(self, event, ...)
                owner = nil
            end)
        end
"#;

fn loaded_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )));
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    // Wrath FrameXML owns UIParent and its OnEvent handler.
    crate::common::load_profile_framexml(&env);
    for (name, toc) in discover_blizzard_addons_for_screen(&ui, ScreenKind::Game) {
        load_addon(&env.loader_env(), &toc).unwrap_or_else(|err| panic!("load {name}: {err}"));
    }
    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec(BLOCKED_ACTION_OBSERVER)
        .expect("install original blocked-action consumer observer");
    env
}

#[cfg(feature = "client-wrath")]
#[test]
fn blocked_action_observer_needs_the_vendor_message_in_each_check() {
    crate::common::grouped_fixture::with_env("protected_method_coverage", loaded_env, |env| {
        env.exec(
            r#"
            local frame = CreateFrame('Frame', 'ProtectedObserver', UIParent)
            A_Admin.SetFrameProtected('ProtectedObserver', true)
            local function blocked_call()
                local owner
                __test_register_blocked_action_observer(function(value) owner = value end)
                A_Admin.SetInCombat(true)
                debug.setstacktaint('ProtectedMethodAddon')
                frame:EnableMouse(true)
                debug.setstacktaint(nil)
                A_Admin.SetInCombat(false)
                return owner
            end
            assert(blocked_call() == 'ProtectedMethodAddon', 'first check')
            assert(blocked_call() == 'ProtectedMethodAddon', 'second check in one session')
            UIParent:UnregisterEvent('ADDON_ACTION_BLOCKED')
            assert(blocked_call() == nil, 'no delivery, no result')
            UIParent:RegisterEvent('ADDON_ACTION_BLOCKED')
            assert(blocked_call() == 'ProtectedMethodAddon', 'delivery restored')
        "#,
        )
        .unwrap();
    });
}

#[test]
fn protected_method_set_id_routes_blocked_event_and_allows_trusted_calls() {
    crate::common::grouped_fixture::with_env("protected_method_coverage", loaded_env, |env| {
        env.exec(
            r#"
            local routed
            __test_register_blocked_action_observer(function(owner) routed = owner end)
            local frame = CreateFrame('Frame', 'ProtectedMethodId', UIParent)
            local events = {}
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('ADDON_ACTION_BLOCKED')
            listener:SetScript('OnEvent', function(_, _, owner, action)
                events[#events + 1] = { owner, action }
            end)
            A_Admin.SetFrameProtected('ProtectedMethodId', true)
            A_Admin.SetInCombat(false)
            debug.setstacktaint('ProtectedMethodAddon')
            frame:SetID(11)
            assert(frame:GetID() == 11, 'out-of-combat insecure SetID must work')
            debug.setstacktaint(nil)
            A_Admin.SetInCombat(true)
            frame:SetID(22)
            assert(frame:GetID() == 22, 'secure combat SetID must work')
            debug.setstacktaint('ProtectedMethodAddon')
            frame:SetID(33)
            debug.setstacktaint(nil)
            assert(frame:GetID() == 22, 'insecure combat SetID must be refused')
            assert(#events == 1, 'blocked action must fire once')
            assert(events[1][1] == 'ProtectedMethodAddon')
            assert(events[1][2] == 'ProtectedMethodId:SetID()')
            assert(routed == 'ProtectedMethodAddon', 'Blizzard handler must receive the event')
        "#,
        )
        .unwrap();
    });
}

fn assert_protected_input_method(method: &str, getter: &str) {
    crate::common::grouped_fixture::with_env("protected_method_coverage", loaded_env, |env| {
        env.exec(&format!(
            r#"
            local routed
            __test_register_blocked_action_observer(function(owner) routed = owner end)
            local frame = CreateFrame('Frame', 'ProtectedInputMethod', UIParent)
            local events = {{}}
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('ADDON_ACTION_BLOCKED')
            listener:SetScript('OnEvent', function(_, _, owner, action)
                events[#events + 1] = {{ owner, action }}
            end)
            A_Admin.SetFrameProtected('ProtectedInputMethod', true)
            A_Admin.SetInCombat(false)
            debug.setstacktaint('ProtectedMethodAddon')
            frame:{method}(true)
            assert(frame:{getter}() == true, '{method} must work outside combat')
            debug.setstacktaint(nil)
            A_Admin.SetInCombat(true)
            frame:{method}(false)
            assert(frame:{getter}() == false, '{method} must work for secure callers')
            debug.setstacktaint('ProtectedMethodAddon')
            frame:{method}(true)
            debug.setstacktaint(nil)
            assert(frame:{getter}() == false, '{method} must be refused in combat')
            assert(#events == 1, '{method} must emit one blocked event')
            assert(events[1][1] == 'ProtectedMethodAddon')
            assert(events[1][2] == 'ProtectedInputMethod:{method}()')
            assert(routed == 'ProtectedMethodAddon', 'Blizzard handler must receive the event')
        "#
        ))
        .unwrap();
    });
}

macro_rules! protected_input_test {
    ($test:ident, $method:literal, $getter:literal) => {
        #[test]
        fn $test() {
            assert_protected_input_method($method, $getter);
        }
    };
}

protected_input_test!(protected_input_mouse, "EnableMouse", "IsMouseEnabled");
protected_input_test!(
    protected_input_wheel,
    "EnableMouseWheel",
    "IsMouseWheelEnabled"
);
protected_input_test!(
    protected_input_keyboard,
    "EnableKeyboard",
    "IsKeyboardEnabled"
);
protected_input_test!(
    protected_input_motion,
    "EnableMouseMotion",
    "IsMouseMotionEnabled"
);
protected_input_test!(
    protected_input_motion_setter,
    "SetMouseMotionEnabled",
    "IsMouseMotionEnabled"
);
protected_input_test!(
    protected_input_click_setter,
    "SetMouseClickEnabled",
    "IsMouseClickEnabled"
);

protected_input_test!(
    protected_input_propagate_clicks,
    "SetPropagateMouseClicks",
    "CanPropagateMouseClicks"
);
protected_input_test!(
    protected_input_propagate_motion,
    "SetPropagateMouseMotion",
    "CanPropagateMouseMotion"
);
protected_input_test!(
    protected_input_parent_scale,
    "SetIgnoreParentScale",
    "IsIgnoringParentScale"
);
protected_input_test!(
    protected_input_collapses,
    "SetCollapsesLayout",
    "CollapsesLayout"
);
// Retail R88n.5r-q3.3 uses a distinct restricted-region bit, not this
// simulator combat/protected-state policy. See screen_clamp_q3.
#[cfg(not(feature = "retail-12-1-5"))]
protected_input_test!(
    protected_input_clamped,
    "SetClampedToScreen",
    "IsClampedToScreen"
);
protected_input_test!(
    protected_input_parent_level,
    "SetUsingParentLevel",
    "IsUsingParentLevel"
);

protected_input_test!(
    protected_input_gamepad_button,
    "EnableGamePadButton",
    "IsGamePadButtonEnabled"
);
protected_input_test!(
    protected_input_gamepad_stick,
    "EnableGamePadStick",
    "IsGamePadStickEnabled"
);
// wowless data/products/{wow,wowt,wowxptr,wowf}/uiobjects.yaml list the method; the lists of
// wow_classic, wow_classic_era and wow_anniversary do not.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
protected_input_test!(
    protected_input_round_layout,
    "SetRoundLayoutToNearestPixel",
    "GetRoundLayoutToNearestPixel"
);
protected_input_test!(
    protected_input_hyperlinks,
    "SetHyperlinksEnabled",
    "GetHyperlinksEnabled"
);

fn assert_protected_transition(
    kind: &str,
    method: &str,
    setup: &str,
    out: &str,
    secure: &str,
    blocked: &str,
    out_check: &str,
    secure_check: &str,
) {
    crate::common::grouped_fixture::with_env("protected_method_coverage", loaded_env, |env| {
        env.exec(&format!(
            r#"
            local frame = CreateFrame('{kind}', 'ProtectedTransition', UIParent)
            {setup}
            local events = {{}}
            local routed
            __test_register_blocked_action_observer(function(owner) routed = owner end)
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('ADDON_ACTION_BLOCKED')
            listener:SetScript('OnEvent', function(_, _, owner, action)
                events[#events + 1] = {{ owner, action }}
            end)
            A_Admin.SetFrameProtected('ProtectedTransition', true)
            A_Admin.SetInCombat(false)
            debug.setstacktaint('ProtectedMethodAddon')
            {out}
            assert({out_check}, '{method} must work outside combat')
            debug.setstacktaint(nil)
            A_Admin.SetInCombat(true)
            {secure}
            assert({secure_check}, '{method} must work for secure callers')
            debug.setstacktaint('ProtectedMethodAddon')
            {blocked}
            debug.setstacktaint(nil)
            assert({secure_check}, '{method} must be refused in combat')
            assert(#events == 1, '{method} must emit one blocked event')
            assert(events[1][1] == 'ProtectedMethodAddon')
            assert(events[1][2] == 'ProtectedTransition:{method}()')
            assert(routed == 'ProtectedMethodAddon', 'Blizzard handler must receive the event')
        "#
        ))
        .unwrap();
    });
}

#[test]
fn protected_transition_button_enabled() {
    assert_protected_transition(
        "Button",
        "SetEnabled",
        "",
        "frame:SetEnabled(false)",
        "frame:SetEnabled(true)",
        "frame:SetEnabled(false)",
        "frame:IsEnabled() == false or frame:IsEnabled() == 0",
        "frame:IsEnabled() == true or frame:IsEnabled() == 1",
    );
}

#[test]
fn protected_transition_scroll_horizontal() {
    assert_protected_transition(
        "ScrollFrame",
        "SetHorizontalScroll",
        "frame:SetSize(100,100); local child = CreateFrame('Frame', nil, frame); child:SetSize(500,500); frame:SetScrollChild(child)",
        "frame:SetHorizontalScroll(10)",
        "frame:SetHorizontalScroll(20)",
        "frame:SetHorizontalScroll(30)",
        "frame:GetHorizontalScroll() == 10",
        "frame:GetHorizontalScroll() == 20",
    );
}

#[test]
fn protected_transition_scroll_vertical() {
    assert_protected_transition(
        "ScrollFrame",
        "SetVerticalScroll",
        "frame:SetSize(100,100); local child = CreateFrame('Frame', nil, frame); child:SetSize(500,500); frame:SetScrollChild(child)",
        "frame:SetVerticalScroll(10)",
        "frame:SetVerticalScroll(20)",
        "frame:SetVerticalScroll(30)",
        "frame:GetVerticalScroll() == 10",
        "frame:GetVerticalScroll() == 20",
    );
}

#[test]
fn protected_transition_cooldown() {
    assert_protected_transition(
        "Cooldown",
        "SetCooldown",
        "",
        "frame:SetCooldown(10, 11)",
        "frame:SetCooldown(20, 21)",
        "frame:SetCooldown(30, 31)",
        "select(2, frame:GetCooldownTimes()) == 11000",
        "select(2, frame:GetCooldownTimes()) == 21000",
    );
}

// Published by text_attribute_event/mod.rs for these clients only.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn protected_transition_rolesets() {
    assert_protected_transition(
        "Frame",
        "SetRolesets",
        "",
        "frame:SetRolesets('alpha')",
        "frame:SetRolesets('beta')",
        "frame:SetRolesets('gamma')",
        "frame:GetRolesetNames()[1] == 'alpha'",
        "frame:GetRolesetNames()[1] == 'beta'",
    );
}

#[test]
fn protected_transition_passthrough() {
    assert_protected_transition(
        "Frame",
        "SetPassThroughButtons",
        "",
        "frame:SetPassThroughButtons('LeftButton')",
        "frame:SetPassThroughButtons('RightButton')",
        "frame:SetPassThroughButtons('MiddleButton')",
        "frame:ShouldButtonPassThrough('LeftButton')",
        "frame:ShouldButtonPassThrough('RightButton') and not frame:ShouldButtonPassThrough('MiddleButton')",
    );
}

#[test]
fn protected_transition_button_enable() {
    assert_protected_transition(
        "Button",
        "Enable",
        "",
        "frame:Disable(); frame:Enable()",
        "frame:Disable()",
        "frame:Enable()",
        "frame:IsEnabled() == true or frame:IsEnabled() == 1",
        "frame:IsEnabled() == false or frame:IsEnabled() == 0",
    );
}

#[test]
fn protected_transition_button_disable() {
    assert_protected_transition(
        "Button",
        "Disable",
        "",
        "frame:Disable()",
        "frame:Enable()",
        "frame:Disable()",
        "frame:IsEnabled() == false or frame:IsEnabled() == 0",
        "frame:IsEnabled() == true or frame:IsEnabled() == 1",
    );
}

#[test]
fn protected_transition_scroll_child() {
    assert_protected_transition(
        "ScrollFrame",
        "SetScrollChild",
        "local a = CreateFrame('Frame',nil,frame); local b = CreateFrame('Frame',nil,frame); local c = CreateFrame('Frame',nil,frame)",
        "frame:SetScrollChild(a)",
        "frame:SetScrollChild(b)",
        "frame:SetScrollChild(c)",
        "frame:GetScrollChild() == a",
        "frame:GetScrollChild() == b",
    );
}

#[test]
fn protected_transition_clamp_insets() {
    assert_protected_transition(
        "Frame",
        "SetClampRectInsets",
        "",
        "frame:SetClampRectInsets(11,0,0,0)",
        "frame:SetClampRectInsets(22,0,0,0)",
        "frame:SetClampRectInsets(33,0,0,0)",
        "frame:GetClampRectInsets() == 11",
        "frame:GetClampRectInsets() == 22",
    );
}

#[test]
fn protected_transition_hit_insets() {
    assert_protected_transition(
        "Frame",
        "SetHitRectInsets",
        "",
        "frame:SetHitRectInsets(11,0,0,0)",
        "frame:SetHitRectInsets(22,0,0,0)",
        "frame:SetHitRectInsets(33,0,0,0)",
        "frame:GetHitRectInsets() == 11",
        "frame:GetHitRectInsets() == 22",
    );
}

#[test]
fn protected_transition_cooldown_unix() {
    assert_protected_transition(
        "Cooldown",
        "SetCooldownUNIX",
        "",
        "frame:SetCooldownUNIX(10,11)",
        "frame:SetCooldownUNIX(20,21)",
        "frame:SetCooldownUNIX(30,31)",
        "select(2,frame:GetCooldownTimes()) == 11",
        "select(2,frame:GetCooldownTimes()) == 21",
    );
}

#[test]
fn protected_transition_cooldown_duration() {
    assert_protected_transition(
        "Cooldown",
        "SetCooldownDuration",
        "",
        "frame:SetCooldownDuration(11)",
        "frame:SetCooldownDuration(21)",
        "frame:SetCooldownDuration(31)",
        "select(2,frame:GetCooldownTimes()) == 11000",
        "select(2,frame:GetCooldownTimes()) == 21000",
    );
}

#[test]
fn protected_transition_cooldown_expiration() {
    assert_protected_transition(
        "Cooldown",
        "SetCooldownFromExpirationTime",
        "",
        "frame:SetCooldownFromExpirationTime(40,11)",
        "frame:SetCooldownFromExpirationTime(50,21)",
        "frame:SetCooldownFromExpirationTime(60,31)",
        "select(2,frame:GetCooldownTimes()) == 11000",
        "select(2,frame:GetCooldownTimes()) == 21000",
    );
}

#[test]
fn protected_transition_cooldown_clear() {
    assert_protected_transition(
        "Cooldown",
        "Clear",
        "frame:SetCooldown(10,11)",
        "frame:Clear()",
        "frame:SetCooldown(20,21)",
        "frame:Clear()",
        "select(2,frame:GetCooldownTimes()) == 0",
        "select(2,frame:GetCooldownTimes()) == 21000",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn protected_transition_roleset_add() {
    assert_protected_transition(
        "Frame",
        "AddRoleset",
        "",
        "frame:AddRoleset('alpha')",
        "frame:SetRolesets('beta'); frame:AddRoleset('gamma')",
        "frame:AddRoleset('delta')",
        "frame:GetRolesetNames()[1] == 'alpha'",
        "table.concat(frame:GetRolesetNames(), ',') == 'beta,gamma'",
    );
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn protected_transition_roleset_remove() {
    assert_protected_transition(
        "Frame",
        "RemoveRoleset",
        "frame:SetRolesets('alpha,beta')",
        "frame:RemoveRoleset('alpha')",
        "frame:SetRolesets('alpha,beta'); frame:RemoveRoleset('beta')",
        "frame:RemoveRoleset('alpha')",
        "frame:GetRolesetNames()[1] == 'beta'",
        "frame:GetRolesetNames()[1] == 'alpha'",
    );
}

#[test]
fn protected_transition_clear_attribute() {
    assert_protected_transition(
        "Frame",
        "ClearAttribute",
        "frame:SetAttribute('x',11)",
        "frame:ClearAttribute('x')",
        "frame:SetAttribute('x',22)",
        "frame:ClearAttribute('x')",
        "frame:GetAttribute('x') == nil",
        "frame:GetAttribute('x') == 22",
    );
}

#[test]
fn protected_transition_clear_attributes() {
    assert_protected_transition(
        "Frame",
        "ClearAttributes",
        "frame:SetAttribute('x',11)",
        "frame:ClearAttributes()",
        "frame:SetAttribute('x',22)",
        "frame:ClearAttributes()",
        "frame:GetAttribute('x') == nil",
        "frame:GetAttribute('x') == 22",
    );
}

#[test]
fn protected_transition_clear_points_offset() {
    assert_protected_transition(
        "Frame",
        "ClearPointsOffset",
        "frame:SetPoint('CENTER', UIParent, 'CENTER', 11, 12)",
        "frame:ClearPointsOffset()",
        "frame:SetPoint('CENTER', UIParent, 'CENTER', 22, 23)",
        "frame:ClearPointsOffset()",
        "select(4, frame:GetPoint(1)) == 0 and select(5, frame:GetPoint(1)) == 0",
        "select(4, frame:GetPoint(1)) == 22 and select(5, frame:GetPoint(1)) == 23",
    );
}

#[test]
fn clear_attribute_reports_existence_without_a_change_callback() {
    crate::common::grouped_fixture::with_env("protected_method_coverage", loaded_env, |env| {
        env.exec(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetAttribute('x', 11)
            local calls = 0
            frame:SetScript('OnAttributeChanged', function() calls = calls + 1 end)
            assert(frame:ClearAttribute('x') == true)
            assert(frame:GetAttribute('x') == nil and calls == 0)
            assert(frame:ClearAttribute('x') == false and calls == 0)
        "#,
        )
        .unwrap();
    });
}

#[test]
fn clear_points_offset_resets_all_points_without_removing_them() {
    crate::common::grouped_fixture::with_env("protected_method_coverage", loaded_env, |env| {
        env.exec(r#"
            local frame = CreateFrame('Frame')
            frame:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 11, 12)
            frame:SetPoint('BOTTOMRIGHT', UIParent, 'BOTTOMRIGHT', 21, 22)
            frame:ClearPointsOffset()
            assert(frame:GetNumPoints() == 2)
            local point, relative, relative_point, x, y = frame:GetPoint(1)
            assert(point == 'TOPLEFT' and relative == UIParent and relative_point == 'TOPLEFT' and x == 0 and y == 0)
            point, relative, relative_point, x, y = frame:GetPoint(2)
            assert(point == 'BOTTOMRIGHT' and relative == UIParent and relative_point == 'BOTTOMRIGHT' and x == 0 and y == 0)
        "#).unwrap();
    });
}

#[test]
fn protected_transition_start_moving() {
    assert_protected_transition(
        "Frame",
        "StartMoving",
        "frame:SetMovable(true)",
        "frame:StartMoving()",
        "frame:StopMovingOrSizing()",
        "frame:StartMoving()",
        "frame:IsDragging()",
        "not frame:IsDragging()",
    );
}

#[test]
fn protected_transition_start_sizing() {
    assert_protected_transition(
        "Frame",
        "StartSizing",
        "frame:SetResizable(true)",
        "frame:StartSizing('BOTTOMRIGHT')",
        "frame:StopMovingOrSizing()",
        "frame:StartSizing('BOTTOMRIGHT')",
        "frame:IsDragging()",
        "not frame:IsDragging()",
    );
}

#[test]
fn protected_transition_stop_moving() {
    assert_protected_transition(
        "Frame",
        "StopMovingOrSizing",
        "frame:SetMovable(true)",
        "frame:StartMoving(); frame:StopMovingOrSizing()",
        "frame:StartMoving()",
        "frame:StopMovingOrSizing()",
        "not frame:IsDragging()",
        "frame:IsDragging()",
    );
}

#[test]
fn protected_transition_cooldown_duration_object() {
    assert_protected_transition(
        "Cooldown",
        "SetCooldownFromDurationObject",
        "local a=C_DurationUtil.CreateDuration(); a:SetTimeFromStart(10,11,1); local b=C_DurationUtil.CreateDuration(); b:SetTimeFromStart(20,21,1); local c=C_DurationUtil.CreateDuration(); c:SetTimeFromStart(30,31,1)",
        "frame:SetCooldownFromDurationObject(a)",
        "frame:SetCooldownFromDurationObject(b)",
        "frame:SetCooldownFromDurationObject(c)",
        "select(2,frame:GetCooldownTimes()) == 11000",
        "select(2,frame:GetCooldownTimes()) == 21000",
    );
}

#[test]
fn protected_transition_defaults() {
    assert_protected_transition(
        "Frame",
        "SetToDefaults",
        "frame:SetSize(11,12)",
        "frame:SetToDefaults()",
        "frame:SetSize(22,23)",
        "frame:SetToDefaults()",
        "frame:GetWidth() == 0",
        "frame:GetWidth() == 22",
    );
}

fn assert_protected_registration(
    method: &str,
    first: &str,
    second: &str,
    third: &str,
    clicks: bool,
) {
    let env = loaded_env();
    env.exec(
        r#"
        RegistrationFrame = CreateFrame('Button', 'ProtectedRegistration', UIParent)
        RegistrationEvents = {}
        RegistrationRouted = nil
        __test_register_blocked_action_observer(function(owner) RegistrationRouted = owner end)
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('ADDON_ACTION_BLOCKED')
        listener:SetScript('OnEvent', function(_, _, owner, action)
            RegistrationEvents[#RegistrationEvents + 1] = {owner, action}
        end)
        A_Admin.SetFrameProtected('ProtectedRegistration', true)
        A_Admin.SetInCombat(false)
    "#,
    )
    .unwrap();
    let assert_registered = |expected: &str| {
        let sim = env.state().borrow();
        let id = sim.widgets.get_id_by_name("ProtectedRegistration").unwrap();
        let frame = sim.widgets.get(id).unwrap();
        let buttons = if clicks {
            &frame.registered_click_buttons
        } else {
            &frame.registered_mouse_buttons
        };
        assert_eq!(buttons.len(), 1);
        assert!(buttons.contains(expected));
    };
    env.exec(&format!("debug.setstacktaint('ProtectedMethodAddon'); RegistrationFrame:{method}('{first}'); debug.setstacktaint(nil)")).unwrap();
    assert_registered(first);
    env.exec(&format!(
        "A_Admin.SetInCombat(true); RegistrationFrame:{method}('{second}')"
    ))
    .unwrap();
    assert_registered(second);
    env.exec(&format!("debug.setstacktaint('ProtectedMethodAddon'); RegistrationFrame:{method}('{third}'); debug.setstacktaint(nil)")).unwrap();
    assert_registered(second);
    env.exec(&format!("assert(#RegistrationEvents == 1 and RegistrationEvents[1][1] == 'ProtectedMethodAddon' and RegistrationEvents[1][2] == 'ProtectedRegistration:{method}()' and RegistrationRouted == 'ProtectedMethodAddon')")).unwrap();
}

#[test]
fn protected_registration_clicks() {
    assert_protected_registration(
        "RegisterForClicks",
        "LeftButtonUp",
        "RightButtonUp",
        "MiddleButtonUp",
        true,
    );
}

#[test]
fn protected_registration_mouse() {
    assert_protected_registration(
        "RegisterForMouse",
        "LeftButton",
        "RightButton",
        "MiddleButton",
        false,
    );
}

#[test]
fn protected_transition_raise() {
    assert_protected_transition(
        "Frame",
        "Raise",
        // A raise of the frame that is already on top does nothing (answer 208,
        // section 5), so `other` takes the top before each checked Raise.
        "frame:SetToplevel(true); frame:Show(); \
         local other = CreateFrame('Frame', nil, UIParent); other:SetToplevel(true); \
         other:Hide(); other:Show(); local previous = frame:GetRaisedFrameLevel()",
        "frame:Raise()",
        "other:Hide(); other:Show(); frame:Raise(); previous = frame:GetRaisedFrameLevel(); \
         other:Hide(); other:Show()",
        "frame:Raise()",
        "frame:GetRaisedFrameLevel() > previous",
        "frame:GetRaisedFrameLevel() == previous",
    );
}

#[test]
fn protected_lower_preserves_hit_order_in_combat() {
    let env = loaded_env();
    env.exec(
        r#"
        -- At equal keys the frame that became visible first is on top (answers 204 and 488).
        local sibling = CreateFrame('Frame', 'ProtectedLowerSibling', UIParent)
        local target = CreateFrame('Frame', 'ProtectedLowerTarget', UIParent)
        for _, frame in ipairs({sibling, target}) do
            frame:SetSize(100, 100)
            frame:SetPoint('CENTER', UIParent, 'CENTER')
            frame:SetFrameStrata('DIALOG')
            frame:SetFrameLevel(100)
            frame:EnableMouse(true)
            -- Raise and Lower act on toplevel frames only (answer 208, section 5).
            frame:SetToplevel(true)
            frame:Show()
        end
        -- With a raised value of its own the sibling is above the lowered target. Two zeros
        -- are a tie, which the order of the mouse list decides (answer 208, section 3).
        sibling:Raise()
        target:Raise()
        LowerEvents = {}
        LowerRouted = nil
        __test_register_blocked_action_observer(function(owner) LowerRouted = owner end)
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('ADDON_ACTION_BLOCKED')
        listener:SetScript('OnEvent', function(_, _, owner, action)
            LowerEvents[#LowerEvents + 1] = {owner, action}
        end)
        A_Admin.SetFrameProtected('ProtectedLowerTarget', true)
        A_Admin.SetInCombat(false)
    "#,
    )
    .unwrap();
    let top = || {
        let mut sim = env.state().borrow_mut();
        sim.ensure_layout_rects();
        let buckets = sim.get_strata_buckets().unwrap().clone();
        let collected =
            sim_gui::iced_app::frame_collect::collect_hittable_frames(&sim.widgets, &buckets);
        collected
            .hittable
            .iter()
            .rev()
            .find_map(|(id, _, _)| {
                let name = sim.widgets.get(*id)?.name.as_deref()?;
                name.starts_with("ProtectedLower").then(|| name.to_owned())
            })
            .unwrap()
    };
    env.exec("debug.setstacktaint('ProtectedMethodAddon'); ProtectedLowerTarget:Lower(); debug.setstacktaint(nil)").unwrap();
    assert_eq!(top(), "ProtectedLowerSibling");
    env.exec("A_Admin.SetInCombat(true); ProtectedLowerTarget:Raise()")
        .unwrap();
    assert_eq!(top(), "ProtectedLowerTarget");
    env.exec("debug.setstacktaint('ProtectedMethodAddon'); ProtectedLowerTarget:Lower(); debug.setstacktaint(nil)").unwrap();
    assert_eq!(top(), "ProtectedLowerTarget");
    env.exec("assert(#LowerEvents == 1 and LowerEvents[1][1] == 'ProtectedMethodAddon' and LowerEvents[1][2] == 'ProtectedLowerTarget:Lower()' and LowerRouted == 'ProtectedMethodAddon')").unwrap();
}

#[test]
fn protected_transition_set_all_points() {
    assert_protected_transition(
        "Frame",
        "SetAllPoints",
        "local a=CreateFrame('Frame',nil,UIParent); local b=CreateFrame('Frame',nil,UIParent); local c=CreateFrame('Frame',nil,UIParent)",
        "frame:SetAllPoints(a)",
        "frame:SetAllPoints(b)",
        "frame:SetAllPoints(c)",
        "select(2,frame:GetPoint(1)) == a",
        "select(2,frame:GetPoint(1)) == b",
    );
}

#[test]
fn clear_attribute_ignores_extra_arguments() {
    let env = loaded_env();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        frame:SetAttribute('x', 11)
        assert(frame:ClearAttribute('x', 99) == true)
        assert(frame:GetAttribute('x') == nil, 'extra arguments must not replace the value')
    "#,
    )
    .unwrap();
}
