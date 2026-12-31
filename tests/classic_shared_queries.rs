//! Stock Classic consumers of queries that have the same model on every later client.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn a_chat_line_marks_only_a_timerunning_sender() {
    run(
        &classic_env(),
        r#"
        local function say(text, guid)
            local arguments = {text, "Muradin", "", "", "", "", 0, 0, "", 0, 1, guid}
            ChatFrame1:Clear()
            A_Admin.FireEvent("CHAT_MSG_SAY", unpack(arguments, 1, 12))
            assert(ChatFrame1:GetNumMessages() == 1, text)
            return ChatFrame1:GetMessageInfo(1)
        end
        local guid = "Player-1-00000002"
        assert(not say("before", guid):find("timerunning-glues-icon", 1, true))
        A_Admin.SetChatTimerunningPlayer(guid, true)
        assert(say("after", guid):find("timerunning-glues-icon", 1, true))
        assert(not say("other", "Player-1-00000003"):find("timerunning-glues-icon", 1, true))
        "#,
    );
}

#[test]
fn the_disable_chat_setting_follows_the_account() {
    run(
        &classic_env(),
        r#"
        local setting = assert(Settings.GetSetting("PROXY_DISABLE_CHAT"))
        assert(setting:GetValue() == false)
        A_Admin.SetChatDisabled(true)
        assert(setting:GetValue() == true)
        C_SocialRestrictions.SetChatDisabled(false)
        assert(setting:GetValue() == false)
        "#,
    );
}

#[test]
fn a_url_index_link_opens_the_supplied_address() {
    let env = classic_env();
    let address = "https://example.invalid/help".to_owned();
    env.state()
        .borrow_mut()
        .indexed_urls
        .insert((41, None), address.clone());
    run(
        &env,
        r#"SetItemRef("urlIndex:41", "|HurlIndex:41|h[Help]|h", "LeftButton")"#,
    );
    assert_eq!(env.state().borrow().last_launched_url, Some(address));
}

#[test]
fn the_performance_tooltip_shows_the_supplied_protocols() {
    run(
        &classic_env(),
        r#"
        A_Admin.SetPerformanceProtocolTypes(2, 1)
        MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton)
        local expected = MAINMENUBAR_COMMUNICATION_PROTOCOL_LABEL:format("UDP", "TCP")
        for line = 1, GameTooltip:NumLines() do
            if _G["GameTooltipTextLeft" .. line]:GetText() == expected then return end
        end
        error("no protocol line")
        "#,
    );
}
