# Auction item buyout

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] A successful buyout must debit the buyout price, remove the purchased item search record, deliver its item/count by mail, and publish the matching numeric auction ID after the original confirmation registers for completion.

- [x] INFERRED (Retail, R88h231): If the wallet no longer covers the confirmed quote, do not debit, remove the listing, or deliver mail. Defer `AUCTION_HOUSE_SHOW_ERROR(Enum.AuctionHouseError.NotEnoughMoney)` so the original popup can close and show the localized error. Native notification and payload for this race are UNKNOWN.

- [x] INFERRED (Retail, R88h231): Buyer mail stores item, count and paid amount separately from the attachment. The original reader uses the invoice flag from `GetInboxText` result 5, then a 12-result buyer record with nil seller, paid amount in result 4, count in result 11 and a Boolean commerce flag in result 12. A rejected invoice lookup returns three nils followed by four zeros (VERIFIED shape, INFERRED selection). Native invoice creation and seller disclosure are UNKNOWN.

- [x] A non-buyout bid must retain the selected listing item ID, level, quantity, remaining time and buyout price. The player is the high bidder and the wallet observers receive `PLAYER_MONEY`. No purchase mail or listing removal occurs. INFERRED: the browse-only scenario uses its existing default duration when no detailed listing exists.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/missing_surface/auction_house/purchases.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::buyout_closes_confirmation_and_delivers_mail`

- `tests/forever_transaction_consumers.rs::bid_confirmation_preserves_original_bid_item_display`

- `tests/ui_fix_65.rs`: Retail refusal, purchase retry and buyer invoice for listings 101 and 102.

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

Native server validation and exact event timing.
