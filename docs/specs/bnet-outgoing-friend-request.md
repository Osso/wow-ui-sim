# Battle.net outgoing friend request

Retail `Blizzard_AddFriend/AddFriendTemplates.lua:204–216` calls `BNSendFriendInvite(name, message)` for a connected Battle.net account. No declaration was found in the pinned generated API documentation.

## What it must do

- [x] INFERRED: The connected Add Friend dialog submits the entered BattleTag, then closes. Record the distinct recipient and message in pending outgoing state, without adding incoming invites or accepted friends.
- [ ] INFERRED: An enabled Real ID recipient can also submit; a repeated recipient is not duplicated; disconnected or unsupported identity modes do not submit a request.

## How it works

- [Battle.net host inputs](../admin-api/battle-net.md)

## Implementation inventory

- `src/c_api/c_battle_net.rs`: outgoing request producer.
- `src/lua_api/globals/real/battle_net_friends.rs`: legacy registration.

## Tests asserting this spec

- `tests/forever_social_requests.rs`: Forever, which has the same function.
- `tests/retail_visible_ui_13.rs`: original Add Friend dialog with two recipient tags.

## Known gaps (current cycle)

- VERIFIED (R88h160): the native usage string accepts `battletag/email`; the original connected dialog routes by the local Real ID/BattleTag capabilities and `@`/`#`. Native recipient validation, note semantics, return and outgoing list/events remain UNKNOWN. The pending vector is a simulator observation, not a native list claim.

## Out of scope

- Network transmission or real account existence.
