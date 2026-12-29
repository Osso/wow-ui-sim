# Classic Battle.net friends

## Scope

Mists, Era and Anniversary. The legacy `BN*` globals read the same friend, game-account, invite and block records as `C_BattleNet`. No Battle.net server is contacted. The return order is the one the stock Lua reads. Clean-room answer 197 (`cleanroom-197.md`, Mists 5.5.4.70631) VERIFIES the game-account values, the offline results and the `BATTLETAG_INVITE_SHOW` payload for Mists; they are INFERRED for Era and Anniversary, and every other value is INFERRED. The account-ID operations follow [bnet-legacy-friend-operations.md](bnet-legacy-friend-operations.md), the friends-of-friends reply follows [bnet-friend-of-friend.md](bnet-friend-of-friend.md).

Wrath uses the older toon and conversation API: [wrath-battle-net-friends.md](wrath-battle-net-friends.md).

## Reads

| Function | Results | Pinned caller |
|---|---|---|
| `BNGetFriendInfo(index)`, `BNGetFriendInfoByID(accountID)` | account ID, account name, BattleTag, isBattleTag, character name, game account ID, client, online, last online, AFK, DND, custom message, note, isFriend, custom message time, canSoR, isReferAFriend, canSummon | `Blizzard_UIPanels_Game/Classic/FriendsFrame.lua:131,1432,1676` |
| `BNGetNumFriendGameAccounts(index)` | number of online game accounts | `FriendsFrame.lua:2170` |
| `BNGetFriendGameAccountInfo(index, i)`, `BNGetGameAccountInfo(gameAccountID)`, `BNGetGameAccountInfoByGUID(guid)` (the last two INFERRED to share the shape) | hasFocus, character, client, realm, realm ID, faction, race, class, always `""`, zone, level (a string), rich presence, custom message, its time, online, game account ID, account ID, AFK, busy, GUID, WoW project ID, realm display name | `FriendsFrame.lua:1686,2177`, `Blizzard_UIParent/Mists/UIParent.lua:1861` |
| `BNGetFriendInviteInfo(index)` | invite ID, account name, isBattleTag | `FriendsFrame.lua:642,767` |
| `C_BattleNet.GetGameAccountInfoByID(gameAccountID)` | the Retail table | `FriendsFrame.lua:1456` |

- Every friend index, also of the `C_BattleNet` queries and `BNGetFriendIndex`, lists the friends with a game online first, then the others, each in record order; a record that is not a friend has no index. Retail, PTR and Forever put the favorites before both groups, online favorites first (INFERRED), as `Blizzard_FriendsFrame/Mainline/FriendsFrame.lua:856-887` reads `1..numBNetFavorite` as favorites. The stock lists take `1..numOnline` as online (`Classic/FriendsFrame.lua:719-733`, `Blizzard_BNet/Classic/BNet.lua:15-21`). The selection is an account, so it follows the friend. `A_Admin.SetBattleNetFriendState(index)` addresses the record order.
- An unknown index, account ID or GUID returns no values.
- Character name, game account ID and client come from the focused online game account, else the first online one; an offline friend has nil, nil, nil and `false` (positions 5 to 8) and 0 game accounts.
- A game account of another client program than `WoW` has `""` at 2, 4, 6 to 11 and 22, 0 at 5 and 21, and nil at 20. Position 20 is nil when no GUID is supplied.
- No Scroll of Resurrection state exists (`canSoR` is false).
- An invite is a BattleTag invite when its friend level is 1.

## Requests

| Function | Effect | Pinned caller |
|---|---|---|
| `BNSendFriendInvite(name, note)`, `BNSendFriendInviteByID(id)` | record one outgoing request per recipient; the ID comes from `BNGetFOFInfo` | `FriendsFrame.lua:1975,2072` |
| `BNCheckBattleTagInviteToUnit(unit)`, `BNCheckBattleTagInviteToGuildMember(name)` | keep the character and fire `BATTLETAG_INVITE_SHOW(name)`, one string (the native client adds the realm when applicable; the simulated units share one realm); `player` and non-player units do nothing | `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:2341,2375` |
| `BNSendVerifiedBattleTagInvite()` | record the request for the kept character | `FriendsFrame.xml:4731` |
| `BNRequestInviteFriend(gameAccountID)` | record a group invite request for an online game account; also on Retail, PTR and Forever | `FriendsFrame.lua:435`, `Blizzard_FriendsFrame/Mainline/FriendsFrame.lua:2428`, Forever `Camelot/FriendsFrame.lua:2149` |
| `BNSummonFriendByIndex(index)` | record a summon when the friend can be summoned; also on Retail, PTR and Forever | `FriendsFrame.lua:184`, `Blizzard_FriendsFrame/Mainline/FriendsFrame.lua:201`, Forever `Camelot/FriendsFrame.lua:196` |

## Test inputs

`A_Admin.SetBattleNetFriendInvite`, `SetBattleNetFriendState`, `SetBattleNetFriendOfFriend(accountID, friendID, name, isMutual)` and, on these clients, `SetBattleNetLocalAccountID(id)` (nil by default, so `BNIsSelf` is false and `BNGetInfo` returns the ID 0).

## Not covered

`BNGetInfo` has no BattleTag on these clients, so the stock add-friend and unit-menu paths reach the requests only when a BattleTag is supplied. Status and broadcast are in [battle-net-account-commands.md](battle-net-account-commands.md).

## Tests

`tests/classic_battle_net_friends.rs`.
