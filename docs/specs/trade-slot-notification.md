# Trade slot notification

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] A successful player item placement must publish TRADE_PLAYER_ITEM_CHANGED with the one-based slot after the model changes.

- [ ] INFERRED: Clicking an occupied player-side slot with an empty cursor in an unaccepted trade withdraws its staged owned bag item, returns the exact stack and source to the cursor, clears the offer, and publishes `TRADE_PLAYER_ITEM_CHANGED`. The window remains open. VERIFIED: Retail `Blizzard_UIPanels_Game_Mainline.toc:35–36` selects `Mainline/TradeFrame.xml:139–156,345–354`, which dispatches `ClickTradeButton`.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/trade_verbs.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::trade_placement_refreshes_original_names`

- `tests/player_requests.rs::trade_player_item_click_withdraws_staged_bag_item`

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

UNKNOWN: Native server validation, exact event timing, accepted-offer withdrawal policy, and removal of synthetic or opponent-side records.
