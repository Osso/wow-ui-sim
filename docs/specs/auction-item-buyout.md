# Auction item buyout

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] A successful buyout must debit the needed money, remove the purchased item search record, deliver its item/count by mail, and publish the matching numeric auction ID after the original confirmation registers for completion.

- [x] The needed money is the price. If the player leads the auction, it is the price minus the present bid of the player. A price above the buyout is reduced to the buyout first. An equal amount passes, and the leading bidder is not refused. VERIFIED (clean-room answer 474; Retail, PTR, Forever, Mists) for the wallet test. INFERRED: the wallet also loses only this amount; what the server charges is UNKNOWN.

- [x] A price below the minimum bid of the listing sends `AUCTION_HOUSE_SHOW_ERROR(Enum.AuctionHouseError.MinBid)` and changes nothing (VERIFIED, 474, same clients). This test precedes the wallet test. INFERRED: a listing that the search results do not hold has no minimum.

- [x] If the wallet is less than the needed money, do not debit, change the listing, or deliver mail, and send `AUCTION_HOUSE_SHOW_ERROR(Enum.AuctionHouseError.NotEnoughMoney)` (VERIFIED, 474, same clients). INFERRED: the event is deferred, so that the original popup can register for it, close and show the localized error.

- [x] A successful bid sends `AUCTION_HOUSE_SHOW_NOTIFICATION(Enum.AuctionHouseNotification.BidPlaced)`; a buyout does not (VERIFIED, 474, same clients).

- [x] INFERRED (Retail, R88h231): Buyer mail stores item, count and paid amount separately from the attachment. The original reader uses the invoice flag from `GetInboxText` result 5, then a 12-result buyer record with nil seller, paid amount in result 4, count in result 11 and a Boolean commerce flag in result 12. A rejected invoice lookup returns three nils followed by four zeros (VERIFIED shape, INFERRED selection). Native invoice creation and seller disclosure are UNKNOWN.

- [x] A non-buyout bid must retain the selected listing item ID, level, quantity, remaining time and buyout price. The player is the high bidder and the wallet observers receive `PLAYER_MONEY`. No purchase mail or listing removal occurs. INFERRED: the browse-only scenario uses its existing default duration when no detailed listing exists.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `crates/sim-housing/src/lua_api/globals/missing_surface/auction_house/purchases.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::buyout_closes_confirmation_and_delivers_mail`

- `tests/forever_transaction_consumers.rs::bid_confirmation_preserves_original_bid_item_display`

- `tests/c_auction_house_bid_purchase.rs`: `leading_bidder_pays_only_the_difference`, `a_bid_below_the_minimum_is_refused`, `a_buyout_at_the_minimum_bid_is_accepted`, `bid_of_another_player_does_not_reduce_the_price`

- `tests/ui_fix_65.rs`: Retail refusal, purchase retry and buyer invoice for listings 101 and 102.

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

Native server validation and exact event timing.
