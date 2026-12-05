# Auction item buyout

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] A successful buyout must debit the buyout price, remove the purchased item search record, deliver its item/count by mail, and publish the matching numeric auction ID after the original confirmation registers for completion.

- [x] A non-buyout bid must retain the selected listing item ID, level, quantity, remaining time and buyout price. The player is the high bidder and the wallet observers receive `PLAYER_MONEY`. No purchase mail or listing removal occurs. INFERRED: the browse-only scenario uses its existing default duration when no detailed listing exists.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/missing_surface/auction_house/purchases.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::buyout_closes_confirmation_and_delivers_mail`

- `tests/forever_transaction_consumers.rs::bid_confirmation_preserves_original_bid_item_display`

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

Native server validation and exact event timing.
