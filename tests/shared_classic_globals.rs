//! Old globals that Retail, PTR and Forever still have and that share the model of the classic
//! clients (docs/specs/shared-classic-globals.md).
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::FriendOfFriend;

fn check(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn a_battle_tag_check_keeps_the_character_for_the_confirmation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        BNCheckBattleTagInviteToUnit("player")
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        C_BattleNet.BNCheckBattleTagInviteToRecentAlly("Player-0-00000000")
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        BNCheckBattleTagInviteToGuildMember("Muradin")
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let sent = &state.bnet_outgoing_friend_requests;
    assert_eq!(sent, &[("Muradin".to_string(), String::new())]);
}

#[test]
fn a_friend_of_a_friend_gets_a_request_by_id() {
    let env = WowLuaEnv::new().unwrap();
    let row = FriendOfFriend {
        id: 202,
        account_name: "Potential".into(),
        mutual: false,
    };
    let mut sim = env.state().borrow_mut();
    sim.world.friend_of_friend_rows.insert(102, vec![row]);
    drop(sim);
    env.exec(r#"BNSendFriendInviteByID(203, "no") BNSendFriendInviteByID(202, "hello")"#)
        .unwrap();
    let state = env.state().borrow();
    let sent = &state.bnet_outgoing_friend_requests;
    assert_eq!(sent, &[("Potential".to_string(), "hello".to_string())]);
}
