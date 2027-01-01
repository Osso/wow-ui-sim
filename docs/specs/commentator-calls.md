# Commentator calls

`C_Commentator` serves the spectator of an arena match. The simulator has no spectated match; the calls give what the client gives then. See [Lua API architecture](../lua-api.md).

## What it must do

- [x] All clients but Wrath have the calls of their own capture. Eight modern calls are absent on Mists, Era and Anniversary.
- [x] The world map of a party or raid with empty slots opens: the stock map asks `FindSpectatedUnit` for each empty slot.
- [x] A call for a spectator gives no value without the spectator context. VERIFIED on Retail (answer 511), INFERRED for the classic clients.
- [x] The camera settings keep what is set. Their first values are the ones of Retail; INFERRED for the classic clients.
- [x] Name and team directories change at once and send their events.
- [x] `GetTrackedSpells` and `GetTrackedSpellsByUnit` give the list and a result; on the classic clients only the list, as their documentation says.

## Implementation inventory

- `src/c_api/c_commentator.rs`: registration, `CommentatorMatch`.
- `src/c_api/c_commentator/settings.rs`: camera settings and directory limits.
- `crates/sim-social/src/c_api/c_commentator/spectator_calls.rs`: calls without a match.
- `crates/sim-social/src/c_api/c_commentator/directories.rs`, `history.rs`, `match_readings.rs`.

## Tests asserting this spec

- `tests/commentator_api.rs`, `tests/classic_party_commands.rs`.

## Known gaps (current cycle)

- No match data and no 3D camera.
