//! The chat tab menu, Open All mail and the rated PvP rewards at the original
//! windows of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// Right-clicks the tab of the default chat window and reads the New Window row.
const NEW_WINDOW_ROW: &str = r#"
    function newWindowRow()
        Menu.GetManager():CloseMenus()
        ChatFrame1Tab:Click('RightButton')
        for _, row in ipairs({Menu.GetManager():GetOpenMenu():GetChildren()}) do
            if row.fontString and row.fontString:GetText() == NEW_CHAT_WINDOW then return row end
        end
        error('the tab menu has no New Window row')
    end
"#;

#[test]
fn the_default_chat_tab_menu_opens_a_new_window() {
    let env = classic_env();
    env.exec(NEW_WINDOW_ROW).unwrap();
    env.exec(
        r#"
        assert(C_ChatInfo.GetNumReservedChatWindows() == 0)
        assert(newWindowRow():IsEnabled(), 'a free window can open')
        newWindowRow():Click()
        assert(StaticPopup_FindVisible('NAME_CHAT'), 'the client asks for the name')
        StaticPopup_Hide('NAME_CHAT')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn reserved_chat_windows_disable_the_new_window_row() {
    let env = classic_env();
    env.exec(NEW_WINDOW_ROW).unwrap();
    let max: u32 = env
        .eval("return Constants.ChatFrameConstants.MaxChatWindows")
        .unwrap();
    env.state().borrow_mut().chat_reserved_windows = max;
    env.exec(
        r#"
        assert(FCF_IsChatWindowIndexReserved(Constants.ChatFrameConstants.MaxChatWindows))
        assert(not newWindowRow():IsEnabled(), 'every window is reserved')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
