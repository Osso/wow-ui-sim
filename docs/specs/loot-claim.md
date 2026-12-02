# Loot item claims

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] An item claim must transfer the supplied stack into an available player bag before clearing its original loot slot.

- [x] The original Retail and Forever loot rows retain their slot indices until the loot window closes or is exhausted; a second row must remain claimable after the first row disappears.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/c_api/new_items.rs; src/lua_api/globals/state_backed_queries.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::loot_claim_reaches_bag`

## Known gaps (current cycle)

None identified by the Forever exact test.

## Out of scope

Native server validation and exact event timing.
