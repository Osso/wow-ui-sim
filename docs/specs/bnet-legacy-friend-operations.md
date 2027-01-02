# Legacy Battle.net friend operations

## Scope

INFERRED on Retail, Forever, Mists, Era and Anniversary; the Classic reads and requests are in [classic-battle-net-friends.md](classic-battle-net-friends.md). The legacy globals and namespace queries read the same supplied friend, invite, selection, local identity and block-list records. They do not contact a Battle.net server.

| Operations | Expected behavior | Pinned evidence |
|---|---|---|
| `BNAcceptFriendInvite`, `BNDeclineFriendInvite` | Remove the supplied pending invite by ID. Acceptance adds an offline friend from the supplied identity, unless already known. | Retail and Forever `Blizzard_FriendsFrame/Mainline/FriendRequestsListTemplates.lua:285` (accept), Retail `:523`, Forever `:527` (decline); historical `data/third-party/warcraft-wiki/patch-api/sources/3.3.5-api-changes.txt` |
| `BNIsFriend`, `BNIsSelf`, `BNGetDisplayName` | Match account identity (including numeric strings from hyperlinks). Name reads resolve supplied accounts or pending invitations. Unknown IDs have no name. | Retail and Forever `Blizzard_UIPanels_Game/Shared/ItemRefHandlersShared.lua:12-20` |
| `BNSetFriendNote`, `BNSetFriendFavoriteFlag`, `BNRemoveFriend` | Update the matching friend by account ID; remove the row; removing the selected friend clears the selection. | Retail `Blizzard_StaticPopup_Game/GameDialogDefs.lua:1700,2826`, Forever `:1732,2878`; Retail `Blizzard_UnitPopup/Standard/UnitPopupButtons.lua:35,52`, Forever `Mainline/UnitPopupButtons.lua:35,52` |
| `BNGetSelectedFriend` (Retail, Mists, Era, Anniversary) | Return the current index of the selected account, or zero when none is selected. | `data/third-party/warcraft-wiki/patch-api/sources/3.3.5-api-changes.txt:30`; existing runtime `BNSetSelectedFriend` |
| `BNIsBlocked`; `BNSetBlocked` (Retail, Mists, Era, Anniversary), `C_BattleNet.SetBlocked` (Forever) | Read or mutate the shared block list; only a supplied account or invite can add a named row. Clearing a selected block clears the selection. | Retail `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1152-1155`, Forever `:1197-1200`; Forever `Blizzard_APIDocumentationGenerated/BattleNetDocumentation.lua:375` and `Blizzard_DeprecatedBattleNet/Deprecated_BattleNet.lua:39`; Mists, Era and Anniversary `Blizzard_UIPanels_Game/Classic/FriendsFrame.lua:1143,1166`, `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1149` |

Friend and block mutations emit the synchronous event and payload from Retail `Blizzard_APIDocumentationGenerated/FriendListDocumentation.lua:439,514,524,544,550` (Forever equivalent). An appended host invite emits `BN_FRIEND_INVITE_ADDED`; acceptance and decline emit `BN_FRIEND_INVITE_REMOVED`; actual list size changes emit `BN_FRIEND_LIST_SIZE_CHANGED` with account ID; note or favorite changes emit `BN_FRIEND_INFO_CHANGED` with current index; actual block changes emit `BN_BLOCK_LIST_UPDATED`.

Native invite-to-account ID translation, unknown-ID handling, duplicate handling and zero selection sentinel are unverified. The supplied invite ID is retained as the simulator account identity unless already used. The model does not fabricate network presence, remote account details or game accounts.

Test for the Classic ignore tab: `tests/classic_friend_selection.rs::classic_ignore_tab_unblocks_a_battle_net_account`.
