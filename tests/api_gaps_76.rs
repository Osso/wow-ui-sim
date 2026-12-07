#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const EXECUTE_CONSOLE: &str = r#"
    RegisterCVar('lane76Brightness', '0')
    RegisterCVar('lane76Contrast', '0')
    DeveloperConsole:ExecuteCommand('lane76Brightness 7')
    DeveloperConsole:ExecuteCommand('lane76Contrast 14')
    assert(GetCVar('lane76Brightness') == '7' and GetCVar('lane76Contrast') == '14')
"#;

const LIST_CONSOLE: &str = r#"
    RegisterCVar('lane76Gamma', '0')
    RegisterCVar('lane76Bloom', '0')
    A_Admin.SetControlKeyDown(true)
    local console = assert(DeveloperConsole)
    for _, key in ipairs({'lane76Gamma', 'lane76Bloom'}) do
        console:Clear()
        local query = key:sub(7):lower()
        console.EditBox:SetText(query)
        console.EditBox:SetCursorPosition(#query)
        console:OnEditBoxTabPressed()
        local found = false
        for _, message in ipairs(console.savedVars.messageHistory) do
            if message[1] == "'" .. key .. "'" then found = true end
        end
        assert(found, 'control-tab must list ' .. key)
    end
"#;

prefork_full_ui_case! {
fn retail_console_exec_writes_two_registered_cvars(env: &WowLuaEnv) {
    env.exec(EXECUTE_CONSOLE).unwrap();
}
}

prefork_full_ui_case! {
fn retail_console_prints_distinct_control_tab_matches(env: &WowLuaEnv) {
    env.exec(LIST_CONSOLE).unwrap();
}
}
