#![cfg(feature = "retail-12-0-0")]

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn retail_chat_info_send_addon_message_supports_dandersframes_call_shape() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().party_group_active = true;
    let result: String = env
        .eval(
            r##"
            assert(type(C_ChatInfo.SendAddonMessage) == "function")
            assert(select("#", C_ChatInfo.SendAddonMessage("DANDERSFRAMES", "H", "PARTY")) == 1)
            assert(C_ChatInfo.SendAddonMessage("DANDERSFRAMES", "H", "PARTY") == Enum.SendAddonMessageResult.Success)
            assert(C_ChatInfo.SendAddonMessage(123, 456, nil, nil) == Enum.SendAddonMessageResult.Success)
            assert(not pcall(C_ChatInfo.SendAddonMessage, "DANDERSFRAMES", "H", true))
            assert(not pcall(C_ChatInfo.SendAddonMessage, "DANDERSFRAMES"))
            return "ok"
            "##,
        )
        .unwrap();
    assert_eq!(result, "ok");
    let records = env.state().borrow();
    assert_eq!(records.message_log.len(), 3);
    assert_eq!(records.message_log[0].channel, "PARTY");
    assert_eq!(records.message_log[2].prefix, "123");
    assert_eq!(records.message_log[2].message, "456");
}

#[test]
fn registered_party_messages_return_to_the_sender() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().party_group_active = true;
    event_log::install(&env);
    env.exec(
        r#"
        C_ChatInfo.RegisterAddonMessagePrefix('ACE')
        assert(C_ChatInfo.SendAddonMessage('ACE', 'one', 'PARTY') == 0)
        assert(C_ChatInfo.SendAddonMessageLogged('ACE', 'two', 'PARTY') == 0)
        assert(C_ChatInfo.SendAddonMessage('OTHER', 'three', 'PARTY') == 0)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    let me: String = env
        .eval("return UnitName('player') .. '-' .. GetNormalizedRealmName()")
        .unwrap();
    assert_eq!(
        event_log::take(&env),
        [
            format!("CHAT_MSG_ADDON|ACE|one|PARTY|{me}||0|0||0"),
            format!("CHAT_MSG_ADDON_LOGGED|ACE|two|PARTY|{me}||0|0||0"),
        ]
    );
}
