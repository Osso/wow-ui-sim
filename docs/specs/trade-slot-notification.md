# Trade slot notification

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] A successful player item placement must publish TRADE_PLAYER_ITEM_CHANGED with the one-based slot after the model changes.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/trade_verbs.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::trade_placement_refreshes_original_names`

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

Native server validation and exact event timing.
