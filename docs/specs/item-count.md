# Item count

`C_Item.GetItemCount(itemInfo, includeBank, includeUses, includeReagentBank, includeAccountBank)` counts the player's items by the place that holds them. Wrath has the same function as the global `GetItemCount`.

VERIFIED: the argument list, the `false` defaults and the single `count` return come from `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua` of each client. Wrath has no such file and no FrameXML caller; its arguments are INFERRED from the later clients.

## What it must do

- [ ] Without flags it counts the backpack, the carried bags, the keyring and worn items. Keyring and worn items are INFERRED.
- [ ] `includeBank` adds the character bank: bank tabs on Retail, PTR and Forever; the bank slots, the bank bags and the bags in the bank bag slots on the classic clients.
- [ ] `includeAccountBank` adds the account bank tabs. The classic clients have none.
- [ ] `includeReagentBank` adds nothing. INFERRED: no supported client has a reagent bank container.
- [ ] `includeUses` counts charges: each item counts as its full charge count. INFERRED. An item without charges counts as one.

## Known gaps

- Used charges are not tracked, so a partly used item counts as full.
- An item on the cursor is not in a bag of the model and does not count.
- UNKNOWN: the native result of `includeUses`, and whether the native count includes worn items and the keyring.

## Consumers

- `ItemUtil.GetCraftingReagentCount`: bank, reagent bank, and account bank unless `characterInventoryOnly`.
- `MerchantFrame.lua` item costs: reagent bank only.
- `Blizzard_Contribution.lua`: bank, uses and reagent bank.
- `UIPanelTemplates.lua`, `Blizzard_ItemUpgradeUI.lua`, `TabardFrame.lua`: `includeBank`.

## Implementation inventory

- `src/c_api/item_count.rs`: places, flags and the sum.
- `crates/sim-inventory/src/lib.rs`: `modern_bank_type`.
- `tools/gen_item_charges.py`: `ItemEffect.Charges` of on-use effects, one file per client in `crates/sim-data-profile/data/item_charges_*.rs`.

## Tests

- `tests/item_count.rs`. Not run yet.
