# Merchant repair

VERIFIED: Forever `Mainline/MerchantFrame.lua:961,977` and `MerchantFrame.xml:268` and Retail `Mainline/MerchantFrame.lua:911,923` and `MerchantFrame.xml:255` query `GetRepairAllCost` and call `RepairAllItems`. Both pinned `ContainerDocumentation.lua:420` declare `PickupContainerItem`; the original `ContainerFrame.lua:1523,1536` (Forever) and `1355,1368` (Retail) call it. The original hammer toggles repair mode at Forever `MerchantFrame.lua:1137–1157` and Retail `MerchantFrame.xml:280–311`. The legacy repair globals have no matching declarations in the two pinned generated documentation inventories.

## What it must do

- [ ] INFERRED: an open repair-capable merchant quotes damaged owned equipment, enables Repair All, and debits the quote and restores durability on a funded repair-all click.
- [ ] INFERRED: healthy equipment yields no repair cost and disables the button.
- [ ] INFERRED: an active hammer click repairs only the selected damaged bag item, charges its quote, leaves the item and cursor contents unchanged, and retains repair mode. An ordinary click outside repair mode still picks up the item.

- [x] **VERIFIED R88h222:** Paper Doll routes a repair-mode equipped slot action through `PickupInventoryItem`; the durability frame refresh reads `UPDATE_INVENTORY_ALERTS` (no payload). **INFERRED:** successful repair-all and equipped-item repair dispatch the alert refresh after settlement, and individual repair uses the same pricing model without transferring the equipment. Native payment/cursor and event order remain UNKNOWN.

- [ ] **VERIFIED R88h222 (Forever 70707):** `GetInventoryAlertStatus(alertIndex)` returns one number for an ordinary alert slot, including `0` for a cleared alert. `GetInventoryItemDurability(equipmentSlot)` returns two numbers when maximum durability is positive, including `0` current durability for a broken item. An empty slot or zero maximum returns no values.

### Repair cost

VERIFIED (answer 130) for Retail 70688 and Mists 70631; INFERRED for the other clients.

- [ ] Base cost = quality factor × subclass cost × lost points, plus 0.5, truncated, at least 1. The subclass cost is in the `DurabilityCosts` row of the item level; a level without a row uses the last row. The factor is in `DurabilityQuality` row 2 × quality + 2.
- [ ] One item costs the base cost with the discount, rounded. Repair All rounds the discounted sum of the base costs.
- [ ] Discount: Friendly 5 %, Honored 10 %, Revered 15 %, Exalted 20 %.
- [ ] An undamaged item, and an item that is not a weapon or armor, costs 0.
- [ ] Without the full price, nothing is repaired and `UI_ERROR_MESSAGE` gives `ERR_NOT_ENOUGH_MONEY`.
- [ ] Repair covers the equipment and the carried bags: backpack, bags 1–4 and the reagent bag (container 5) of Retail, PTR and Forever. On Mists, Wrath, Era and Anniversary container 5 is a bank bag and is not repaired.
- [ ] Each client reads its own build. Anniversary is the 1.15.9 client and reads the Era tables.

## How it works

- [Retail inventory transactions](retail-inventory-transactions.md)

## Implementation inventory

- `src/c_api/merchant_repair.rs`: shared quote and settlement.
- `tools/gen_repair_costs.py`: the two tables of each client.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: distinct equipped durability inputs through the original repair button.
- `tests/classic_merchant.rs`: two published costs (Mists), the last row, the discount of Repair All, the shortage error.
- `tests/retail_visible_ui_43.rs`: Retail costs and discounts.
- `tests/carried_bag_range.rs`: which bags Repair All and the repair cursor cover, on all clients.

## Known gaps (current cycle)

- [ ] UNKNOWN: guild-funded repair.
- [ ] The merchant has no faction in the model. A host sets `merchant_repair_discount`; without it there is no discount.
- [ ] UNKNOWN: the item's repair cost modifier. No `ItemSparse` column has that name; the model uses 1.
- [ ] The shared item table has Retail levels and classes, so a cost on another client can differ from the native cost.

## Out of scope

Native server settlement and guild funding.
