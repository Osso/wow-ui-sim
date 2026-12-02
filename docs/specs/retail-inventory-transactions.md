# Retail inventory transactions

The original Retail trade, Auction House, mail, bank, and merchant panels settle local transactions against the same player inventory and wallet. The [producer investigation](../wiki/investigations/retail-visible-ui-audit9.md) records pinned consumer selection and the limits of R88h153 native evidence.

## What it must do

- [ ] Return cancelled trade offers to their source slots with their original quantities. INFERRED: if a different stack occupies the source slot, use a vacant general bag slot; keep the trade when the return cannot complete.
- [ ] Move a successfully posted auction's quantity out of its source stack, into escrow, and debit the displayed deposit once. Do not publish a confirmation request for an immediate local post. INFERRED: a cancelled local listing returns its item to a vacant general bag slot without minting a bid refund.
- [ ] Debit attached copper and the displayed postage before creating local inbox mail. Keep the draft and balance unchanged if the wallet cannot pay the total. Claiming the attachment credits exactly its copper.
- [ ] Move an entire right-clicked Character Bank stack between a purchased bank tab and player bags. Warband bulk deposit must respect host item restrictions and the original Include Reagents checkbox. An unavailable destination must not consume the source stack.
- [ ] Personal Repair All must quote the damaged equipment and player bags, debit the same quote, and restore durability only when the merchant can repair and the wallet can pay.
- [ ] Merchant right-click sale must remove the priced stack, credit its vendor value, and record the stack for buyback. Buying it back must debit the buyback price and return the stack once.
- [ ] Left-clicking an empty, permitted Guild Bank slot with an owned bag stack must store the stack and clear the cursor. A denied deposit must not move either payload.

## How it works

- [Retail audit 9 producer investigation](../wiki/investigations/retail-visible-ui-audit9.md)
- [Existing Forever inventory receipts](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/c_api/new_items.rs`: shared removal, receipt, and bag-change publication.
- `src/lua_api/globals/trade_verbs.rs`: outgoing offer payload and rollback.
- `src/lua_api/globals/mail_verbs.rs`: draft debit and inbox delivery.
- `src/lua_api/globals/missing_surface/auction_house/posting.rs`: item/commodity posting and local escrow.
- `src/c_api/container_inventory.rs`, `src/c_api/forever_startup/bank_access/item_moves.rs`: container-use routing and bank moves.
- `src/lua_api/globals/real/merchant_purchases.rs`, `src/lua_api/globals/real/merchant_repair/repair_all.rs`: personal sale, buyback, and repair.
- `src/lua_api/globals/real/guild_bank_withdrawal.rs`: deposit uses the existing guild item collection and notification.

## Tests asserting this spec

- `tests/retail_visible_ui_9_transactions.rs`: original UI routes, with two distinct amounts, stacks or durability inputs per case.

## Known gaps (current cycle)

- [ ] Discover the native durability price and discount inputs. Until then, INFERRED quotes use the lost durability fraction of each item's existing vendor value, rounded up to copper.
- [ ] Discover native bank stacking, filter precedence, full-storage behavior, and event order. INFERRED local moves select vacant slots in purchased tab order.

## Out of scope

Guild-funded repair, live financial services, native settlement latency, and the War Mode button covered by `merge/api-gaps-48`.
