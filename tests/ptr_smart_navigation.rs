#![cfg(any(feature = "client-ptr", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::lua_api::WowLuaEnv;

fn navigation_env() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let name = "Blizzard_GamepadSmartNavigation";
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &[name], &[]);
    assert!(loaded.iter().any(|addon| addon == name));
    env.exec(
        r#"
        local nav = assert(SmartNavigation)
        local panel = CreateFrame('Frame', nil, UIParent)
        nav.activeInfo = {frame = panel}
        nav.isCursorSuspended = false
        events = {}
        local function receiver(label)
            local button = CreateFrame('Button', nil, panel)
            for _, script in ipairs({'OnEnter','OnLeave','OnMouseDown','OnMouseUp'}) do
                button:SetScript(script, function(self, key)
                    local suffix = type(key) == 'string' and ':' .. key or ''
                    table.insert(events, label .. ':' .. script .. suffix)
                end)
            end
            return button
        end
        first, second = receiver('A'), receiver('B')
    "#,
    )
    .unwrap();
    env
}

#[test]
fn ptr_selection_moves_focus_between_the_original_navigators_buttons() {
    navigation_env().exec(r#"
        SmartNavigation:SelectButton(first)
        SmartNavigation:SelectButton(first)
        SmartNavigation:SelectButton(second)
        assert(second:IsHighlightLocked() and not first:IsHighlightLocked())
        assert(table.concat(events, ',') == 'A:OnEnter,A:OnLeave,B:OnEnter', table.concat(events, ','))
    "#).unwrap();
}

/// SimpleScriptRegionAPIDocumentation.lua:106-126: FocusEnter/FocusExit
/// dispatch OnEnter/OnLeave; fromMouseMotion defaults to true.
#[test]
fn ptr_focus_methods_dispatch_enter_leave_with_default_and_explicit_motion() {
    navigation_env()
        .exec(
            r#"
        focused = {}
        for _, name in ipairs({'OnEnter', 'OnLeave'}) do
            first:SetScript(name, function(_, fromMouseMotion)
                focused[#focused + 1] = name .. ':' .. tostring(fromMouseMotion)
            end)
        end
        first:FocusEnter()
        first:FocusEnter(false)
        first:FocusExit()
        first:FocusExit(false)
        local expected = 'OnEnter:true,OnEnter:false,OnLeave:true,OnLeave:false'
        assert(table.concat(focused, ',') == expected, table.concat(focused, ','))
    "#,
        )
        .unwrap();
}

/// SimpleScriptRegionAPIDocumentation.lua:596-616: MouseDown/MouseUp
/// dispatch OnMouseDown/OnMouseUp; button defaults to LeftButton.
#[test]
fn ptr_mouse_methods_dispatch_down_up_with_default_and_explicit_right_button() {
    navigation_env().exec(r#"
        moused = {}
        for _, name in ipairs({'OnMouseDown', 'OnMouseUp'}) do
            first:SetScript(name, function(_, button)
                moused[#moused + 1] = name .. ':' .. tostring(button)
            end)
        end
        first:MouseDown()
        first:MouseDown('RightButton')
        first:MouseUp()
        first:MouseUp('RightButton')
        local expected = 'OnMouseDown:LeftButton,OnMouseDown:RightButton,OnMouseUp:LeftButton,OnMouseUp:RightButton'
        assert(table.concat(moused, ',') == expected, table.concat(moused, ','))
    "#).unwrap();
}

#[test]
fn ptr_scripted_input_rejects_tainted_and_secret_arguments_before_dispatch() {
    navigation_env().exec(r#"
        local calls = 0
        for _, name in ipairs({'OnEnter', 'OnLeave', 'OnMouseDown', 'OnMouseUp'}) do
            first:SetScript(name, function() calls = calls + 1 end)
        end
        local secrets = {secretwrap(true), secretwrap(true), secretwrap('LeftButton'), secretwrap('LeftButton')}
        local methods = {'FocusEnter', 'FocusExit', 'MouseDown', 'MouseUp'}
        first:AddForbiddenAspects(Enum.ForbiddenAspect.ScriptedInput)
        for i, method in ipairs(methods) do
            local function tainted() return first[method](first) end
            debug.setobjecttaint(tainted, 'PtrSmartNavigationProbe')
            local ok, err = pcall(tainted)
            assert(not ok and tostring(err):find("forbidden aspect 'ScriptedInput'", 1, true), err)
            local secretOk, secretErr = pcall(first[method], first, secrets[i])
            assert(not secretOk and tostring(secretErr):find('does not accept secret arguments', 1, true), secretErr)
        end
        assert(calls == 0, calls)
        first:FocusEnter()
        first:MouseDown()
        assert(calls == 2, calls)
    "#).unwrap();
}

#[test]
fn ptr_activation_dispatches_mouse_scripts_to_the_current_button() {
    navigation_env().exec(r#"
        local nav = SmartNavigation
        nav.currentButton = first
        nav:Click()
        nav.currentButton = second
        nav:RightClick()
        local expected = 'A:OnMouseDown:LeftButton,A:OnMouseUp:LeftButton,B:OnMouseDown:RightButton,B:OnMouseUp:RightButton'
        assert(table.concat(events, ',') == expected, table.concat(events, ','))
        second:Disable()
        nav:Click()
        second:Enable()
        second.blockSmartNavClick = true
        nav:RightClick()
        assert(#events == 4)
        second.blockSmartNavClick = false
        second.OnSmartNavClick = function() table.insert(events, 'override') end
        nav:Click()
        assert(#events == 5 and events[5] == 'override')
    "#).unwrap();
}
