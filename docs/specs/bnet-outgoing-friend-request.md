# Battle.net outgoing friend request

Retail `Blizzard_AddFriend/AddFriendTemplates.lua:204–216` calls `BNSendFriendInvite(name, message)` for a connected Battle.net account. No declaration was found in the pinned generated API documentation.

## What it must do

- [ ] INFERRED: The connected Add Friend dialog submits the entered BattleTag or an enabled Real ID recipient, then closes. Record the distinct recipient and message in pending outgoing state, without adding incoming invites or accepted friends.
- [ ] INFERRED: A repeated recipient is not duplicated; disconnected or unsupported identity modes do not submit a request.

## How it works

- [Battle.net host inputs](../admin-api/battle-net.md)

## Implementation inventory

- `src/c_api/c_battle_net.rs`: outgoing request producer.
- `src/lua_api/globals/real/battle_net_friends.rs`: legacy registration.

## Tests asserting this spec

- `tests/retail_visible_ui_13.rs`: original Add Friend dialog with two recipient tags.

## Known gaps (current cycle)

- Native validation, server acknowledgement and pending request representation UNKNOWN (R88h160).

## Out of scope

- Network transmission or real account existence.
