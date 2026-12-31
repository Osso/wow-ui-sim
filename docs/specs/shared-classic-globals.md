# Old globals of the modern clients

Retail, PTR and Forever still have many globals of the older clients. Those that have a model on the classic clients use the same model. The captures of wowless (Retail 12.1.7.71423, Forever 71427) list the names (VERIFIED); the behavior is INFERRED from the classic clients unless a line says otherwise.

## What it must do

### BattleTag invites

- [ ] `BNCheckBattleTagInviteToUnit(unit)`, `BNCheckBattleTagInviteToGuildMember(name)` and `C_BattleNet.BNCheckBattleTagInviteToRecentAlly(guid)` keep the character. The player, a unit that is no player and an unknown ally do nothing.
- [ ] The modern clients do not have `BATTLETAG_INVITE_SHOW` (VERIFIED: event captures). What the client shows after the check is UNKNOWN; the simulator shows nothing.
- [ ] `C_BattleNet.SendVerifiedBattleNetFriendInvite()` without a name sends the request to the kept character, once (`Deprecated_BattleNet.lua:26`).
- [ ] `BNSendFriendInviteByID(id, note)` sends a request to a friend of a friend.
- [ ] `ConfirmBNRequestInviteFriend(id, tank, healer, damage)` sends the same group request as `BNRequestInviteFriend` (`QuestSession.lua:679`).

## Tests

`tests/shared_classic_globals.rs`
