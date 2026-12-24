#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn retail_macro_line_callback_dispatches_once_and_continues_after_errors() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local calls = {}
        TargetUnit = function(name) table.insert(calls, name) end
        local set = C_Macro.SetMacroExecuteLineCallback
        set(function() table.insert(calls,'replaced') end)
        assert(select('#',set(function(...)
            table.insert(calls,select('#',...) .. ':' .. (...))
            error('line error')
        end)) == 0)
        for _,bad in ipairs({1,false,'bad'}) do assert(not pcall(set,bad)) end
        local ok,err = pcall(set,nil)
        assert(not ok and err:find('Usage: C_Macro.SetMacroExecuteLineCallback(callback)',1,true))
        collectgarbage('collect')
        C_Macro.RunMacroText('/target player\n# comment\n\n-ignored\n/target focus')
        assert(table.concat(calls,',') == '1:/target player,1:/target focus')
    "#,
        )
        .unwrap();
}

prefork_full_ui_case! {
fn retail_macro_button_runs_a_stored_macro_until_stopmacro(env: &WowLuaEnv) {
    env.exec(r#"
        local seen = {}
        SLASH_STOREDPROBE1 = '/storedprobe'
        SlashCmdList.STOREDPROBE = function(msg) seen[#seen + 1] = msg end
        local id = CreateMacro('StoredProbe', 'INV_Misc_QuestionMark',
            '/storedprobe one\n/stopmacro [combat]\n/storedprobe two\n/stopmacro\n/storedprobe three')
        local button = CreateFrame('Button', 'StoredProbeButton', UIParent, 'SecureActionButtonTemplate')
        button:SetAttribute('type', 'macro')
        for _, macro in ipairs({ id, 'StoredProbe' }) do
            seen = {}
            button:SetAttribute('macro', macro)
            local handler = button:GetScript('OnClick')
            handler(button, 'LeftButton', false)
            if #seen == 0 then handler(button, 'LeftButton', true) end
            assert(table.concat(seen, ',') == 'one,two', table.concat(seen, ','))
        end
        DeleteMacro(id)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn retail_original_macro_manager_routes_to_a_private_edit_box(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_Macro.SetMacroExecuteLineCallback == nil)
        local message, owner
        SLASH_W24PROBE1 = '/w24probe'
        SlashCmdList.W24PROBE = function(msg, editBox) message, owner = msg, editBox end
        C_Macro.RunMacroText('/w24probe sample')
        assert(message == 'sample' and owner and owner ~= DEFAULT_CHAT_FRAME.editBox)
    "#).unwrap();
}
}
