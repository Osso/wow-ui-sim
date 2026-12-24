# Battle.net whisper, status and broadcast

## What it must do

Clients: all except Wrath. The functions change local state; no network service is contacted.

- [ ] `C_BattleNet.SendWhisper(bnetAccountID, text)` returns `true` for a friend who is online (INFERRED), then fires `CHAT_MSG_BN_WHISPER_INFORM` with the text, the account name (argument 2) and the account ID (argument 13). A refused whisper returns `false` and fires nothing.
- [ ] `C_BattleNet.SetAFK(isAFK)` and `SetDND(isDND)` default to `true`. `BNGetInfo` returns them as results 5 and 6 (VERIFIED consumer: `Classic/FriendsFrame.lua:525`). `BN_INFO_CHANGED` follows a change (INFERRED).
- [ ] `C_BattleNet.SetCustomMessage(text)` sets result 4 of `BNGetInfo`. `BN_CUSTOM_MESSAGE_CHANGED` follows without an account (VERIFIED consumer: `Classic/FriendsFrame.lua:342-348`).
- [ ] `GetAccountInfoByID`, `GetGameAccountInfoByID`, `GetFriendGameAccountInfo` and `GetFriendNumGameAccounts` read the supplied friends.

## Limits

- AFK and DND are independent. The vendor status menu sets DND without a call to clear AFK, so the native client probably clears the other flag (INFERRED).
- Mists, Era and Anniversary have no supplied account identity: `BNGetInfo` returns an empty BattleTag and the ID 0, and `BNFeaturesEnabled` is false.

## Implementation inventory

- `src/c_api/c_battle_net.rs`, `src/c_api/c_battle_net/outgoing.rs`, `src/lua_api/globals/real/battle_net_account.rs`.

## Tests asserting this spec

- `tests/classic_battle_net.rs`, `tests/p1200_rest.rs`, `tests/patch_12_0_1_social.rs`.
