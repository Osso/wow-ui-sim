# Guild bank item withdrawal

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [ ] Right-click withdrawal must transfer the supplied stack into player bags, consume one permitted stack withdrawal, and retain the source if storage is unavailable.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/real/guild_bank_withdrawal.rs; src/lua_api/globals/bank_storage_verbs.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::guild_bank_withdrawal_reaches_player_bags`

## Known gaps (current cycle)

- [ ] Exact consumer proof pending.

## Out of scope

Native server validation and exact event timing.
