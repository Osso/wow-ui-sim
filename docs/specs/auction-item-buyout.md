# Auction item buyout

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] A successful buyout must debit the buyout price, remove the purchased item search record, deliver its item/count by mail, and publish the matching numeric auction ID after the original confirmation registers for completion.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/missing_surface/auction_house/purchases.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::buyout_closes_confirmation_and_delivers_mail`

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

Native server validation and exact event timing.
