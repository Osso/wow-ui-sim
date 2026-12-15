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
fn retail_original_macro_manager_routes_to_a_private_edit_box(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_Macro.SetMacroExecuteLineCallback == nil)
        local message, owner
        SLASH_W24PROBE1 = '/w24probe'
        SlashCmdList.W24PROBE = function(msg, editBox) message, owner = msg, editBox end
        C_Macro.RunMacroText('/w24probe sample')
        assert(message == 'sample' and owner and owner ~= DEFAULT_CHAT_FRAME.editBox)
        local outfits = C_TransmogOutfitInfo
        local id = outfits.AddNewOutfit('Raid',135771)
        outfits.ClearOutfit()
        C_Macro.RunMacroText('/outfit 1')
        assert(outfits.GetActiveOutfitID() == id, 'a single command must not toggle twice')
        C_Macro.RunMacroText('/outfit 1')
        assert(outfits.GetActiveOutfitID() == 0)
    "#).unwrap();
}
}
