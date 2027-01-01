# Battle.net whisper, status and broadcast

## What it must do

Clients: all except Wrath. The functions change local state; no network service is contacted.

- [ ] `C_BattleNet.SendWhisper(bnetAccountID, text)` returns `true` for a friend who is online (INFERRED), then fires `CHAT_MSG_BN_WHISPER_INFORM` with the text, the account name (argument 2) and the account ID (argument 13). A refused whisper returns `false` and fires nothing.
- [ ] `C_BattleNet.SetAFK(isAFK)` and `SetDND(isDND)` default to `true`. `BNGetInfo` returns them as results 5 and 6 (VERIFIED consumer: `Classic/FriendsFrame.lua:525`). `BN_INFO_CHANGED` has no arguments and comes after the status changes; only a change sends it (INFERRED).
- [ ] AFK and DND are one status value, so one command ends the other status. VERIFIED on Retail (clean-room answer 191): the request clears the other flag. Mists: native behaviour UNKNOWN; the simulated server uses the same exclusive result (INFERRED). Other clients: INFERRED.
- [ ] `C_BattleNet.SetCustomMessage(text)` sets result 4 of `BNGetInfo`. `BN_CUSTOM_MESSAGE_CHANGED` follows without an account (VERIFIED consumer: `Classic/FriendsFrame.lua:342-348`).
- [ ] `GetAccountInfoByID`, `GetGameAccountInfoByID`, `GetFriendGameAccountInfo` and `GetFriendNumGameAccounts` read the supplied friends.
- [ ] The number arguments of `C_BattleNet` accept a numeric string: the link of a chat name carries the account ID as text (VERIFIED consumer: `UnitPopupSharedUtil.GetBNetAccountInfo`).
- [ ] `GetAccountInfoByGUID` accepts the GUID of a character of the friend and returns the friend with that game account. VERIFIED consumers: `UnitPopupUtils.lua` and `SocialQueueUtil_GetRelationshipInfo` pass a player GUID. An account GUID gives the first game account (INFERRED).
- [ ] `gameAccountInfo.playerGuid` of a supplied friend is the GUID of the character in the format `Player-<realm>-<id>`, and `GetAccountInfoByGUID` finds the friend with it. VERIFIED consumers: `FriendsFrame_BattlenetInviteByIndex` (Retail, PTR) and `UnitPopupSharedUtils.lua` (Mists, Era, Anniversary). The field is nilable; whether native gives it for an offline character is UNKNOWN.

## Limits

- Mists, Era and Anniversary have no BattleTag: `BNGetInfo` returns an empty one, the account ID that `A_Admin.SetBattleNetLocalAccountID` supplied (else 0), and `BNFeaturesEnabled` is false.

## Implementation inventory

- `src/c_api/c_battle_net.rs`, `src/c_api/c_battle_net/outgoing.rs`, `crates/sim-social/src/lua_api/globals/real/battle_net_account.rs`.

## Tests asserting this spec

- `tests/classic_battle_net.rs`, `tests/c_battle_net_probes.rs`, `tests/p1200_rest.rs`, `tests/patch_12_0_1_social.rs`.
