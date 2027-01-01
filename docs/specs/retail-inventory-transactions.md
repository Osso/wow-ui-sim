# Retail inventory transactions

The original Retail trade, Auction House, mail, bank, and merchant panels settle local transactions against the same player inventory and wallet. The [producer investigation](../wiki/investigations/retail-visible-ui-audit9.md) records pinned consumer selection and the limits of R88h153 native evidence.

## What it must do

- [ ] VERIFIED (R88h247, Retail 70688 publication): `GetInventoryItemDurability` returns no values if the equipped item is absent or the prepared maximum is zero. A nonzero maximum publishes `(current, maximum)` even when current is zero. The original EquipmentManager exposes the pair for Head and Main Hand. Exact native swap event timing is UNKNOWN.


- [ ] Return cancelled trade offers to their source slots with their original quantities. INFERRED: if a different stack occupies the source slot, use a vacant general bag slot; keep the trade when the return cannot complete.
- [ ] Move a successfully posted auction's quantity out of its source stack, into escrow, and debit the displayed deposit once. Do not publish a confirmation request for an immediate local post. INFERRED: a cancelled local listing returns its item to a vacant general bag slot without minting a bid refund.
- [ ] Debit attached copper and the displayed postage before creating local inbox mail. Keep the draft and balance unchanged if the wallet cannot pay the total. Claiming the attachment credits exactly its copper.
- [ ] Move an entire right-clicked Character Bank stack between a purchased bank tab and player bags. Warband bulk deposit must respect host item restrictions and the original Include Reagents checkbox. An unavailable destination must not consume the source stack.
- [ ] Personal Repair All must quote the damaged equipment and player bags, debit the same quote, and restore durability only when the merchant can repair and the wallet can pay.
- [x] VERIFIED (Retail R88h234): An eligible equipped repair click takes priority over ordinary equipment pickup, including an over-budget refusal. INFERRED: Locally settle the existing positive per-item quote in place if affordable; a missing quote consumes the click without transferring the item or changing durability or balance. VERIFIED (R88h235): the native shortfall reports ID 47, `ERR_NOT_ENOUGH_MONEY`. INFERRED: the simulator sends the shipped Lua message type and localized text through `UI_ERROR_MESSAGE`. The original Lua payload, sound and acknowledgment remain UNKNOWN.
- [ ] Merchant right-click sale must remove the priced stack, credit its vendor value, and record the stack for buyback. Buying it back must debit the buyback price and return the stack once.
- [ ] Left-clicking an empty, permitted Guild Bank slot with an owned bag stack must store the stack and clear the cursor. A denied deposit must not move either payload.

- [x] INFERRED (R88h247): An owned Trade offer shows the offered copy’s level and supplied socket rows. This does not determine native trade eligibility or partner-side presentation.
- [x] INFERRED (R88h247): A manual Paper Doll swap retains both copies’ supplied durability. The ordinary alert refresh reflects the newly equipped copy. The native event order and unset durability encoding are UNKNOWN.

- [x] INFERRED (R88h247): A collected heirloom’s original row creates one copy in the first free general carried slot. An uncollected item is not created. Native full-storage feedback and destination priority are UNKNOWN.

## How it works

- [Retail audit 9 producer investigation](../wiki/investigations/retail-visible-ui-audit9.md)
- [Existing Forever inventory receipts](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `crates/sim-inventory/src/lib.rs`: shared removal and receipt.
- `src/c_api/new_items.rs`: bag-change publication.
- `src/lua_api/globals/trade_verbs.rs`: outgoing offer payload and rollback.
- `src/lua_api/globals/mail_verbs.rs`: draft debit and inbox delivery.
- `crates/sim-housing/src/lua_api/globals/missing_surface/auction_house/posting.rs`: item/commodity posting and local escrow.
- `src/c_api/container_inventory.rs`, `crates/sim-items/src/c_api/forever_startup/bank_access/item_moves.rs`: container-use routing and bank moves.
- `src/lua_api/globals/real/merchant_purchases.rs`, `src/c_api/merchant_repair.rs`: personal sale, buyback, and repair.
- `crates/sim-items/src/lua_api/globals/real/guild_bank_withdrawal.rs`: deposit uses the existing guild item collection and notification.

## Tests asserting this spec

- `tests/retail_visible_ui_9_transactions.rs`: original UI routes, with two distinct amounts, stacks or durability inputs per case.
- `tests/retail_visible_ui_43.rs`: original equipment hover and bag quote with supplied repair rates and discount.
- `tests/ui_fix_66.rs`: original Paper Doll repair click with an affordable quote, short funds, and no quote.

- `tests/ui_fix_70.rs`: original Trade hovers, Paper Doll swaps and heirloom creation.

## Known gaps (current cycle)

- VERIFIED R88h214 (Retail 70688): full durability, two missing DurabilityCosts rows, an unsupported class/subclass, or a missing DurabilityQuality row yield zero. A primary cost-row miss tries the stored key. Weapon subclasses 0–21 and armor subclasses 0–8 select their own multipliers.
- VERIFIED: positive wear product adds 0.5 in f32 before truncation to i64, uses the low 32 bits, and substitutes one for zero on quality-row success. The final merchant-adjusted product uses the active rounding mode; the simulator uses round-half-even (default mode). Discount tiers 4/5/6/7 select 5/10/15/20%, and the separate race-flag path selects 20%.
- INFERRED: supplied item keys, cost/quality rates and resolved merchant discount outcome are local scenario inputs. The wear product multiplies lost durability by the two supplied rates. With no supplied pricing, no Retail quote is available. Non-Retail inferred pricing is unchanged.
- [ ] UNKNOWN: native row-key derivation, exact wear product operands/order for all paths, actual durability/quality table values, and live merchant discount context. No synthetic test rate is a native measurement.
- [ ] Discover native bank stacking, filter precedence, full-storage behavior, and event order. INFERRED local moves select vacant slots in purchased tab order.

## Out of scope

Guild-funded repair, live financial services, native settlement latency, and the War Mode button covered by `merge/api-gaps-48`.
