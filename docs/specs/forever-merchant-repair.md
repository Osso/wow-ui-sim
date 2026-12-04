# Merchant repair

VERIFIED: the Forever and Retail original MerchantFrame repair-all refresh calls `GetRepairAllCost` before enabling the repair button; the original click calls `RepairAllItems`.

## What it must do

- [ ] INFERRED: an open repair-capable merchant quotes damaged owned equipment, enables Repair All, and debits the quote and restores durability on a funded repair-all click.
- [ ] INFERRED: healthy equipment yields no repair cost and disables the button.
- [ ] INFERRED: an active hammer click repairs only the selected damaged bag item, charges its quote, leaves the item and cursor contents unchanged, and retains repair mode. An ordinary click outside repair mode still picks up the item.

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
