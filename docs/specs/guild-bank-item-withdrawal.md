# Guild bank item withdrawal

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] Right-click withdrawal must transfer the supplied stack into player bags, consume one permitted stack withdrawal, and retain the source if storage is unavailable.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/real/guild_bank_withdrawal.rs; crates/sim-items/src/lua_api/globals/bank_storage_verbs.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::guild_bank_withdrawal_reaches_player_bags`

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

Native server validation and exact event timing.
