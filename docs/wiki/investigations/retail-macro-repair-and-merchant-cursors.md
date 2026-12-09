# Retail placed macros, equipped repair, and merchant cursors

**VERIFIED:** Audit 47 traced four fixable failures to simulator producers. R88h234 distinguishes native requests from live settlement.

## Producer boundaries

- **VERIFIED (selected UI):** The normal Retail action button uses `UseAction` for its secure action and `GameTooltip:SetAction` for hover (`Blizzard_ActionBar/Blizzard_ActionBar.toc`, `Shared/ActionButton.lua`; `Blizzard_FrameXML/SecureTemplates.lua`). **INFERRED:** Resolve the placed macro and send its stored body through the existing macro executor. Do not use its `#showtooltip` spell as the command. Native phase, execution context, and conditions beyond the modeled commands are UNKNOWN.
- **VERIFIED (Retail 70688):** The paper-doll `PickupInventoryItem` checks repair mode before equipment pickup, and an amount above the wallet causes a refusal. **INFERRED:** In the local simulator, settle a supplied positive quote in place using the equipped repair path. A missing quote consumes the repair click without transfer. Live debit, durability and notification order are UNKNOWN.
- **VERIFIED (Retail 70688):** The `keystone:` chat link carries item, challenge map and level, four ordered affix IDs, and a resilient level. `Mainline/ItemRef.lua` routes the link to `C_TooltipInfo.GetHyperlink`; the slotted receptacle reads instance modifiers by a separate route. Local composition uses the existing item and challenge data; live line indices are UNKNOWN.
- **VERIFIED (Retail 70688):** `Mainline/ContainerFrame.lua` sends a selected slot through `C_Container.PickupContainerItem` for an ordinary refundable offer. The native branch requests that destination before clearing the cursor. Its nonrefundable price helper calls `BuyMerchantItem`, which clears the cursor before making an untargeted request. **INFERRED:** Locally settle the requested placement using the existing inventory and payment model; keep the first-free rule for untargeted checkout. Native post-request placement is UNKNOWN.

**UNKNOWN (trade):** Native reject versus acceptance reset after an edit is not established. The selected stock UI applies the item and acceptance events independently; neither event substitutes for the other.

## Sources

- [Audit 47 original-consumer tests](../../../tests/ui_fix_66.rs)
- [Macro action association](../../specs/macro-action-showtooltip.md)
- [Inventory transactions](../../specs/retail-inventory-transactions.md)
- [Hyperlink tooltip requests](../../specs/tooltip-hyperlink.md)
- [Bag purchases](../../specs/bag-purchase-and-merchant-actions.md)

## See Also

- [[consumer-selection-and-red-proof]] — selected consumer and RED proof requirements
- [[retail-visible-ui-audit9]] — earlier inventory settlement boundaries
