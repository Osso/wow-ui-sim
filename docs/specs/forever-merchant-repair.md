# Merchant repair

VERIFIED: Forever `Mainline/MerchantFrame.lua:961,977` and `MerchantFrame.xml:268` and Retail `Mainline/MerchantFrame.lua:911,923` and `MerchantFrame.xml:255` query `GetRepairAllCost` and call `RepairAllItems`. Both pinned `ContainerDocumentation.lua:420` declare `PickupContainerItem`; the original `ContainerFrame.lua:1523,1536` (Forever) and `1355,1368` (Retail) call it. The original hammer toggles repair mode at Forever `MerchantFrame.lua:1137–1157` and Retail `MerchantFrame.xml:280–311`. The legacy repair globals have no matching declarations in the two pinned generated documentation inventories.

## What it must do

- [ ] INFERRED: an open repair-capable merchant quotes damaged owned equipment, enables Repair All, and debits the quote and restores durability on a funded repair-all click.
- [ ] INFERRED: healthy equipment yields no repair cost and disables the button.
- [ ] INFERRED: an active hammer click repairs only the selected damaged bag item, charges its quote, leaves the item and cursor contents unchanged, and retains repair mode. An ordinary click outside repair mode still picks up the item.

- [x] **VERIFIED R88h222:** Paper Doll routes a repair-mode equipped slot action through `PickupInventoryItem`; the durability frame refresh reads `UPDATE_INVENTORY_ALERTS` (no payload). **INFERRED:** successful repair-all and equipped-item repair dispatch the alert refresh after settlement, and individual repair uses the same pricing model without transferring the equipment. Native payment/cursor and event order remain UNKNOWN.

- [ ] **VERIFIED R88h222 (Forever 70707):** `GetInventoryAlertStatus(alertIndex)` returns one number for an ordinary alert slot, including `0` for a cleared alert. `GetInventoryItemDurability(equipmentSlot)` returns two numbers when maximum durability is positive, including `0` current durability for a broken item. An empty slot or zero maximum returns no values.

## How it works

- [Retail inventory transactions](retail-inventory-transactions.md)

## Implementation inventory

- `src/c_api/merchant_repair.rs`: shared quote and settlement.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: distinct equipped durability inputs through the original repair button.

## Known gaps (current cycle)

- [ ] UNKNOWN: native pricing and guild-funded repair.

## Out of scope

Native server settlement, discounts, and guild funding.
