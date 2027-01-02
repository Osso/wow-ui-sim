# Battle.net friend-of-friend replies

INFERRED Retail 12.1.5 behavior from `Blizzard_FriendsFrame/Mainline/FriendsFriendsFrame.lua:223,235,267`. VERIFIED game publication in `data/project/secure-publication/retail-12-1-5-70688.csv:4815,4819,4828`.

## What it must do

- [ ] `BNRequestFOFInfo` selects the supplied result for a Battle.net account and signals `BN_REQUEST_FOF_SUCCEEDED` when present; no remote request is made.
- [x] `BNGetNumFOF` counts mutual and potential rows for the specified account.
- [x] `BNGetFOFInfo` indexes the selected result after applying both requested filters and returns account ID, name and mutual status.
- [x] The original `FriendsFriendsFrameMixin:Update` displays the supplied rows for the selected account.

## Implementation inventory

- `crates/sim-social/src/lua_api/globals/real/battle_net_friends/friend_of_friend.rs` — local reply selection and row queries.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — host-supplied per-account rows and selected account.

## Tests asserting this spec

- `tests/forever_social_requests.rs` — Forever, which has the same functions.
- `tests/api_gaps_78_consumers.rs` — `friends_friends_panel_uses_requested_accounts`.

## Known gaps

- [ ] UNKNOWN native request/reply timing, missing-account handling and row order.

## Out of scope

- Battle.net network access and remote discovery.
