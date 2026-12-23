# Item count

`C_Item.GetItemCount(itemInfo, includeBank, includeUses, includeReagentBank, includeAccountBank)` counts the player's items by the place that holds them. Wrath has the same function as the global `GetItemCount`.

VERIFIED: the argument list, the `false` defaults and the single `count` return come from `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua` of each client. Wrath has no such file and no FrameXML caller; its arguments are INFERRED from the later clients.

## What it must do

- [ ] Without flags it counts worn items, equipped bags, the backpack and the contents of the carried bags, with the reagent bag. VERIFIED for Retail (clean-room 99), INFERRED for the others. The keyring of Forever and the classic clients also counts (INFERRED); Retail has none.
- [ ] `includeBank` adds the character bank: bank tabs on Retail, PTR and Forever; the bank slots, the bank bags and the bags in the bank bag slots on the classic clients.
- [ ] `includeAccountBank` adds the account bank tabs (Retail 12 to 16). An unavailable account bank adds nothing.
- [ ] `includeReagentBank` adds nothing, because no supported client has a reagent bank. VERIFIED for Retail and PTR, INFERRED for the others.
- [ ] `includeUses` gives the sum of charges only if the count is above zero, the item does not stack and its last charge destroys it (negative `ItemEffect.Charges`). All other items keep their count. VERIFIED for Retail and PTR, INFERRED for the others.
- [ ] INFERRED: the charge sum reads carried items only. Such an item only in the bank gives 0 with `includeBank` and `includeUses`.

## Known gaps

- Used charges are not tracked, so a partly used item counts as full.
- An item with one destroying charge is not in the charge data. It counts as one, also in the bank, where the rule above gives 0.
- UNKNOWN: a use-spell field of the item can change the native `includeUses` result.
- An item on the cursor is not in a bag of the model and does not count. The native result is UNKNOWN.
- Retail, PTR and Forever: `bag_info` keeps the item ID of an equipped bag that is taken off, so that bag counts one time too many.

## Consumers

- `ItemUtil.GetCraftingReagentCount`: bank, reagent bank, and account bank unless `characterInventoryOnly`.
- `MerchantFrame.lua` item costs: reagent bank only.
- `Blizzard_Contribution.lua`: bank, uses and reagent bank.
- `UIPanelTemplates.lua`, `Blizzard_ItemUpgradeUI.lua`, `TabardFrame.lua`: `includeBank`.

## Implementation inventory

- `src/c_api/item_count.rs`: places, flags and the sum.
- `crates/sim-inventory/src/lib.rs`: `modern_bank_type`.
- `tools/gen_item_charges.py`: negative `ItemEffect.Charges` of on-use effects and `ItemSparse.Stackable`, one file per client in `crates/sim-data-profile/data/item_charges_*.rs`.

## Tests

- `tests/item_count.rs`. Not run yet.
