# Wrath Battle.net friends

## Scope

Wrath only. The stock 3.3.5 `BN*` globals read the Battle.net friend, game-account and invite records that the other clients use. No Battle.net server is contacted. No Wrath image was available: every result and event below is INFERRED from the stock Wrath Lua and public API lists unless marked UNKNOWN.

An unknown index or ID returns no values.

## Connection

`BNFeaturesEnabled`, `BNConnected` and `BNFeaturesEnabledAndConnected` read one connection state, which is on by default (`SimState.bnet_connection`; no `A_Admin` input on Wrath). While it is off or not connected, `BNGetNumFriends` and `BNGetNumFriendInvites` report 0 and no friend index exists; reads by ID still answer.

## Friends and toons

| Function | Results | Stock reader |
|---|---|---|
| `BNGetFriendInfo(index)`, `BNGetFriendInfoByID(presenceID)` | presence ID, given name, surname, toon name, toon ID, client, online, last online, AFK, DND, broadcast, note, isFriend, broadcast time | `FriendsFrame.lua:2161,2376` |
| `BNGetFriendInviteInfo(index)` | invite ID, given name, surname, nil message, time sent, nil days | `FriendsFrame.lua:677` |
| `BNGetNumFriendToons(index)` | number of online game accounts | `FriendsFrame.lua:2426` |
| `BNGetToonInfo(toonID)`, `BNGetFriendToonInfo(index, toon)` | focus, name, client, realm, faction (0 Horde, 1 Alliance, else nil), race, class, nil guild, zone, level, game text | `FriendsFrame.lua:2164,2386,2467` |
| `BNGetCustomMessageTable()` | table of broadcasts by friend index, online count, offline count | `FriendsFrame.lua:1195` |

- Given name and surname are the account name split at the first space; the surname of a one-word name is `""`.
- The toon is the focused online game account, else the first online one. An offline friend has nil toon name, toon ID and client. Only online game accounts are toons.
- Level is a string, and `""` for a client that is not `WoW`.
- Friend indices list the friends with a game online first, then the others, each in record order; a record that is not a friend has no index. The stock lists take `1..numOnline` as online (`FriendsFrame.lua:380-400`, `BNConversations.lua:181-183`). The selection is an account, so it follows the friend. `A_Admin.SetBattleNetFriendState(index)` addresses the record order.

`BNIsFriend`, `BNIsSelf`, `BNRemoveFriend`, `BNSetFriendNote`, `BNAcceptFriendInvite` and `BNDeclineFriendInvite` follow [bnet-legacy-friend-operations.md](bnet-legacy-friend-operations.md). `A_Admin.SetBattleNetLocalAccountID` supplies the account that `BNIsSelf` reports.

## Whisper

`BNSendWhisper(presenceID, text)` returns nothing. The stock chat box resolves the typed name with `GetAutoCompletePresenceID`; account names are [autocomplete candidates](wrath-autocomplete-results.md). An accepted whisper (online friend, at most 4078 bytes) is logged and fires `CHAT_MSG_BN_WHISPER_INFORM`.

## Conversations

A conversation has a number and the account IDs of its friends. The local player is implicit and is not listed (UNKNOWN whether the native list holds the player).

| Function | Effect or results |
|---|---|
| `BNCreateConversation(id1, id2)` | True for two different online friends, else false. On the next timer pass: `BN_CHAT_CHANNEL_CREATE_SUCCEEDED`, `BN_CHAT_CHANNEL_JOINED`, notice `YOU_JOINED_CONVERSATION` |
| `BNInviteToConversation(number, presenceID)` | Adds an online friend, up to 9 besides the player; notice `MEMBER_JOINED` |
| `BNLeaveConversation(number)` | Notice `YOU_LEFT_CONVERSATION`, removes it, `BN_CHAT_CHANNEL_LEFT` |
| `BNListConversation(number)` | `CHAT_MSG_BN_CONVERSATION_LIST` with the account names |
| `BNSendConversationMessage(number, text)` | Logs the message. UNKNOWN: the echo needs the local account name, which is not modeled, so no chat event fires |
| `BNGetConversationInfo(number)` | `true`; the native value is UNKNOWN and the stock only truth-tests it |
| `BNGetNumConversationMembers(number)` | member count, 0 for no conversation |
| `BNGetConversationMemberInfo(number, index)` | account ID, toon ID or nil, account name |

`BNRemoveFriend` takes the friend out of every conversation with the `MEMBER_LEFT` notice; a conversation without another member ends with `BN_CHAT_CHANNEL_LEFT` (INFERRED).

`A_Admin.SetBattleNetConversation(number, accountID...)` supplies another player's conversation that holds the local player; no account ID removes it. A new one fires `BN_CHAT_CHANNEL_JOINED` and the joined notice. An invalid number or unknown account is an error.

## Local account

| Function | Effect or results |
|---|---|
| `BNGetInfo()` | presence ID (`A_Admin.SetBattleNetLocalAccountID`, else nil), toon ID (nil: no local toon is modeled), broadcast, AFK, DND (`FriendsFrame.lua:2346`, `BNet.lua:297`) |
| `BNSetAFK(flag)`, `BNSetDND(flag)` | One status, so never both |
| `BNSetCustomMessage(text)` | Stores the broadcast; `BN_CUSTOM_MESSAGE_CHANGED` follows |
| `BNReportPlayer(presenceID, type, comment)` | Records the report |

## Blocks

`BNSetBlocked(presenceID, blocked)` changes the [account block list](bnet-legacy-friend-operations.md). `BNSetToonBlocked(presenceID, blocked)` changes a second list for characters: the name is the character of a game account ID, else the account name of a friend or invite ID; another ID adds no row. `BNIsToonBlocked`, `BNGetNumBlockedToons`, `BNGetBlockedToonInfo(index)` (presence ID, name), `BNSetSelectedToonBlock(index)` and `BNGetSelectedToonBlock` read it. A change fires `BN_BLOCK_LIST_UPDATED`.

## Requests

`BNSendFriendInvite` and `BNSendFriendInviteByID` record one outgoing request per recipient. The friends-of-friends functions follow [bnet-friend-of-friend.md](bnet-friend-of-friend.md); `BNGetFOFInfo(presenceID, mutual, potential, index)` returns ID, given name, surname, isMutual (`FriendsFrame.lua:2720`).

## Tests

`tests/wrath_battle_net_friends.rs`.
