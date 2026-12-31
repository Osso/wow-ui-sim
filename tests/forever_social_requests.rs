//! The Battle.net friend and invitation requests that Forever shares with Retail
//! (specs: docs/specs/bnet-friend-of-friend.md, docs/specs/bnet-outgoing-friend-request.md,
//! docs/specs/spell-confirmation-prompts.md).
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::FriendOfFriend;

#[test]
fn friends_of_a_friend_follow_the_supplied_rows() {
    let env = WowLuaEnv::new().unwrap();
    let mutual = FriendOfFriend {
        id: 201,
        account_name: "Mutual".into(),
        mutual: true,
    };
    {
        let mut sim = env.state().borrow_mut();
        sim.world.friend_of_friend_rows.insert(101, vec![mutual]);
    }
    env.exec(
        r#"
        BNRequestFOFInfo(101)
        local mutual, potential = BNGetNumFOF(101)
        assert(mutual == 1 and potential == 0)
        local id, name, isMutual = BNGetFOFInfo(true, false, 1)
        assert(id == 201 and name == 'Mutual' and isMutual)
        assert(BNGetFOFInfo(false, true, 1) == nil)
        assert(BNGetNumFOF(102) == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn a_friend_request_by_name_is_recorded_once() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Only a connected account with a BattleTag can ask by BattleTag.
        A_Admin.SetPlayerBattleNetInfo("Player#1000", 7, "", false, false, false, false, true)
        BNSendFriendInvite("Aster#1234", "Hello") BNSendFriendInvite("Aster#1234")
        "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    let expected = [("Aster#1234".to_string(), "Hello".to_string())];
    assert_eq!(sim.bnet_outgoing_friend_requests, expected);
}

#[test]
fn both_answers_remove_the_spell_confirmation_prompt() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for id, answer in pairs({ [401] = AcceptSpellConfirmationPrompt, [402] = DeclineSpellConfirmationPrompt }) do
            A_Admin.QueueSpellConfirmationPrompt({
                spellID = id, confirmType = Enum.ConfirmationPromptUIType.StaticText, text = "Leave?",
                duration = 30, currencyID = 0, currencyCost = 0, difficultyID = 0,
                displayItemID = 0, itemContext = 0, treasureContextLevel = 0,
            })
            assert(#GetSpellConfirmationPromptsInfo() == 1)
            answer(id)
            assert(#GetSpellConfirmationPromptsInfo() == 0)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn a_declined_channel_invite_is_no_longer_pending() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "A_Admin.ReceiveChatChannelInvite('Raiders', 'Aster') DeclineChannelInvite('Raiders')",
    )
    .unwrap();
    let sim = env.state().borrow();
    assert!(sim.pending_chat_channel_invites.is_empty());
}
