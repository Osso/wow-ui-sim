//! Battle.net whispers, status and game accounts on Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

const UTHER: i32 = 100_001;
const UTHER_GAME_ACCOUNT: i32 = 200_001;

const WATCH_EVENTS: &str = r#"
    A_Admin.SetManualClock(100)
    seen = {}
    local watcher = CreateFrame('Frame')
    for _, event in ipairs({
        'BN_INFO_CHANGED', 'BN_CUSTOM_MESSAGE_CHANGED', 'CHAT_MSG_BN_WHISPER_INFORM',
    }) do
        watcher:RegisterEvent(event)
    end
    watcher:SetScript('OnEvent', function(_, event, ...)
        seen[#seen + 1] = {event = event, args = {...}}
    end)
"#;

fn watched_env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(WATCH_EVENTS).unwrap();
    env
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn a_battle_net_whisper_from_the_chat_box_comes_back_as_sent() {
    let env = watched_env();
    env.exec(
        r#"
        ChatFrameUtil.SendBNetTell('Uther')
        local editBox = ChatFrameUtil.GetActiveWindow()
        editBox:SetText('hello there')
        editBox:SendText()
        assert(#seen == 1 and seen[1].event == 'CHAT_MSG_BN_WHISPER_INFORM', #seen)
        "#,
    )
    .unwrap();
    env.exec(&format!(
        r#"
        local args = seen[1].args
        assert(args[1] == 'hello there' and args[2] == 'Uther' and args[13] == {UTHER})
        assert(C_BattleNet.SendWhisper({UTHER}, 'again') == true and #seen == 2)
        assert(C_BattleNet.SendWhisper(-1, 'nobody') == false and #seen == 2)
        "#
    ))
    .unwrap();
    let state = env.state().borrow();
    let sent = state
        .message_log
        .iter()
        .filter(|m| m.kind == "bnet_whisper");
    let texts: Vec<_> = sent.map(|m| m.message.as_str()).collect();
    assert_eq!(texts, ["hello there", "again"]);
    drop(state);
    assert_no_lua_errors(&env);
}

#[test]
fn a_friend_who_is_offline_gets_no_battle_net_whisper() {
    let env = watched_env();
    for account in &mut env.state().borrow_mut().bnet_friends[0].game_accounts {
        account.is_online = false;
    }
    env.exec(&format!(
        "assert(C_BattleNet.SendWhisper({UTHER}, 'hello') == false and #seen == 0)"
    ))
    .unwrap();
}

#[test]
fn the_battle_net_status_and_broadcast_reach_the_account_info() {
    let env = watched_env();
    env.exec(
        r#"
        local function status() return select(5, BNGetInfo()) end
        local afk, dnd = status()
        assert(afk == false and dnd == false)

        C_BattleNet.SetAFK()
        A_Admin.AdvanceTime(.1)
        afk, dnd = status()
        assert(afk == true and dnd == false)
        assert(#seen == 1 and seen[1].event == 'BN_INFO_CHANGED')

        C_BattleNet.SetAFK(true)
        A_Admin.AdvanceTime(.1)
        assert(#seen == 1, 'the same value changes nothing')

        C_BattleNet.SetDND(true)
        A_Admin.AdvanceTime(.1)
        afk, dnd = status()
        assert(afk == false and dnd == true and #seen == 2, 'DND ends AFK')
        assert(seen[2].event == 'BN_INFO_CHANGED' and #seen[2].args == 0)

        assert(C_BattleNet.SetCustomMessage('Ready for raid') == true)
        A_Admin.AdvanceTime(.1)
        assert(select(4, BNGetInfo()) == 'Ready for raid')
        assert(#seen == 3 and seen[3].event == 'BN_CUSTOM_MESSAGE_CHANGED')
        assert(#seen[3].args == 0, 'the own text has no account')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_game_account_is_found_by_its_id() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        local account = C_BattleNet.GetGameAccountInfoByID({UTHER_GAME_ACCOUNT})
        assert(account.gameAccountID == {UTHER_GAME_ACCOUNT})
        assert(account.clientProgram == BNET_CLIENT_WOW and account.isOnline == true)
        assert(account.isGameAFK == false and account.isGameBusy == false)
        assert(account.areaName == 'Stormwind City')
        assert(C_BattleNet.GetGameAccountInfoByID(-1) == nil)

        assert(C_BattleNet.GetAccountInfoByID({UTHER}).accountName == 'Uther')
        -- The link of a chat name carries the account ID as text.
        assert(C_BattleNet.GetAccountInfoByID('{UTHER}').accountName == 'Uther')
        assert(C_BattleNet.GetGameAccountInfoByID('{UTHER_GAME_ACCOUNT}').isOnline)
        assert(C_BattleNet.GetFriendAccountInfo('1').accountName == 'Uther')
        assert(not pcall(C_BattleNet.GetAccountInfoByID, 'Uther'))
        assert(C_BattleNet.GetFriendNumGameAccounts(1) == 2)
        local first = C_BattleNet.GetFriendGameAccountInfo(1, 1)
        assert(first.gameAccountID == {UTHER_GAME_ACCOUNT})
        "#
    ))
    .unwrap();
    assert_no_lua_errors(&env);
}
