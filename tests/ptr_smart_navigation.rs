#![cfg(feature = "client-ptr")]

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
