#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn legacy_friend_identity_and_mutations() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local a, b = C_BattleNet.GetFriendAccountInfo(1), C_BattleNet.GetFriendAccountInfo(2)
        local one, two = a.bnetAccountID, b.bnetAccountID
        assert(BNIsFriend(one) and BNIsFriend(two) and not BNIsFriend(98765))
        assert(BNGetDisplayName(one) == a.accountName and BNGetDisplayName(two) == b.accountName)
        assert(BNGetDisplayName(98765) == nil)
        A_Admin.SetPlayerBattleNetInfo('Player#1', 98765)
        assert(BNIsSelf(98765) and not BNIsSelf(one))
        local event = CreateFrame('Frame')
        local seen = {}
        event:RegisterEvent('BN_FRIEND_INFO_CHANGED')
        event:SetScript('OnEvent', function(_, _, index) seen[#seen+1] = index end)
        BNSetFriendNote(one, 'first note'); BNSetFriendNote(two, 'second note')
        BNSetFriendFavoriteFlag(one, false); BNSetFriendFavoriteFlag(two, true)
        a, b = C_BattleNet.GetFriendAccountInfo(1), C_BattleNet.GetFriendAccountInfo(2)
        assert(a.note == 'first note' and b.note == 'second note')
        assert(not a.isFavorite and b.isFavorite and seen[1] == 1 and seen[2] == 2)
    "#).unwrap();
}

#[test]
fn legacy_invites_and_block_list_share_model() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local f = CreateFrame('Frame')
        local seen = {}
        for _, event in ipairs({'BN_FRIEND_INVITE_REMOVED','BN_FRIEND_LIST_SIZE_CHANGED','BN_BLOCK_LIST_UPDATED'}) do f:RegisterEvent(event) end
        f:SetScript('OnEvent', function(_, event, id) seen[#seen+1] = {event, id} end)
        A_Admin.SetBattleNetFriendInvite(1, 501, 'First', 'First#5', 1, 123)
        A_Admin.SetBattleNetFriendInvite(2, 502, 'Second', 'Second#6', 1, 456)
        BNAcceptFriendInvite(501); BNDeclineFriendInvite(502)
        assert(BNGetNumFriendInvites() == 0 and BNIsFriend(501) and not BNIsFriend(502))
        assert(seen[1][1] == 'BN_FRIEND_INVITE_REMOVED' and seen[2][2] == 501)
        assert(seen[3][1] == 'BN_FRIEND_INVITE_REMOVED')
        local block = BNSetBlocked or C_BattleNet.SetBlocked
        local id = C_BattleNet.GetFriendAccountInfo(1).bnetAccountID
        block(id, true); block(501, true); block(id, false)
        assert(not BNIsBlocked(id) and BNIsBlocked(501))
        assert(BNGetNumBlocked() == 1 and BNGetBlockedInfo(1) == 501)
        assert(seen[4][1] == 'BN_BLOCK_LIST_UPDATED' and seen[6][1] == 'BN_BLOCK_LIST_UPDATED')
        BNRemoveFriend(501); BNRemoveFriend(id)
        assert(not BNIsFriend(501) and not BNIsFriend(id))
        assert(seen[7][2] == 501 and seen[8][2] == id)
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn legacy_selected_friend_reads_selected_index() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("BNSetSelectedFriend(1); assert(BNGetSelectedFriend() == 1); BNSetSelectedFriend(2); assert(BNGetSelectedFriend() == 2)").unwrap();
}
