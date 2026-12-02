# Retail visible UI audit 9

Eight Retail 70783 inventory and copper failures reached their original controls. The [transaction spec](../../specs/retail-inventory-transactions.md) states the local contract; R88h153 distinguishes Retail 70783 consumer behavior from Retail 70688 request paths.

## Producer boundaries

- **VERIFIED (R88h153):** The ordinary open-trade Cancel hides the frame, and its OnHide calls `CloseTrade`. Rollback therefore belongs to both `CloseTrade` and the cancellation path. `TRADE_PLAYER_ITEM_CHANGED` carries a one-based offer slot, not a bag slot.
- **VERIFIED (R88h153):** `PostItem` and `PostCommodity` return `needsConfirmation`, not success. The prior producer recorded a listing and debit without taking its stack. **INFERRED:** Local posting settles immediately into escrow; local cancellation returns the escrowed item directly and leaves the listing intact if there is no free slot.
- **VERIFIED (R88h153):** Send supplies staged copper and C.O.D. separately from its Lua arguments. The inbox claim already credits the wallet. **INFERRED:** Debit staged copper and the existing postage quote before delivery; `MAIL_FAILED()` permits a retry when the debit cannot complete.
- **VERIFIED (R88h153):** The fourth `UseContainerItem` argument is a bank type, while a bank-slot right-click omits it. The Warband checkbox writes `bankAutoDepositReagents`; the bulk API receives only the type. **INFERRED:** Deposit or withdraw to a vacant slot, and classify bulk reagents with catalog Tradegoods plus items used by the existing blacksmithing recipe catalog. The refund prompt projects the existing owned-item refund observations.
- **VERIFIED (R88h153):** Personal Repair All passes no guild argument; the quote's second value controls enablement. The Bag and Merchant panels use `UseContainerItem` for a sale and `BuybackItem(index)` for repurchase. Guild Bank slot left-click calls `PickupGuildBankItem`. **INFERRED:** Quote from vendor value and lost durability, retain a sold stack in the existing buyback list, and require view plus deposit permission for the target guild tab.

## Evidence limits

**UNKNOWN:** Native slot collisions, auction escrow/return timing, outgoing postage failure event, exact Warband reagent eligibility and placement, durability pricing, and transfer acknowledgement order. These are simulator policies, not live service conformance.

**VERIFIED (separate branch):** `merge/api-gaps-48` has the original War Mode button test for both desired-state directions and the atlas response. There is no duplicate War Mode code in this lane.

## Sources

- Pinned Retail 70783: `Blizzard_UIPanels_Game_Mainline.toc`, `Blizzard_AuctionHouseUI.toc`, `Blizzard_MailFrame.toc`, and `Blizzard_GuildBankUI_Mainline.toc` select the original controls. The selected bank and container declarations are `BankDocumentation.lua:20`, `ItemDocumentation.lua:19`, `ContainerDocumentation.lua:584`; `AuctionHouseDocumentation.lua:847–885` declares the posting calls. The merchant and guild deposit legacy calls are cited by original consumer in R88h153.
- R88h153: original 70783 calls and comparison native 70688 request boundaries; no live settlement trace.

## See Also

- [[forever-visible-ui-audit8]]
- [[consumer-selection-and-red-proof]]
