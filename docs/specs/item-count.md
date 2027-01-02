# Item count

`C_Item.GetItemCount(itemInfo, includeBank, includeUses, includeReagentBank, includeAccountBank)` counts the player's items by the place that holds them. Wrath has the same function as the global `GetItemCount`.

VERIFIED: the argument list, the `false` defaults and the single `count` return come from `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua` of each client. Wrath has no such file and no FrameXML caller; its arguments are INFERRED from the later clients.

## What it must do

- [ ] Without flags it counts worn items, equipped bags, the backpack and the contents of the carried bags, with the reagent bag. VERIFIED for Retail (clean-room 99), INFERRED for the others. The keyring of Forever and the classic clients also counts (INFERRED); Retail has none.
- [ ] `includeBank` adds the character bank: bank tabs on Retail, PTR and Forever; the bank slots, the bank bags and the bags in the bank bag slots on the classic clients.
- [ ] `includeAccountBank` adds the account bank tabs of `Enum.BagIndex` (Retail 12 to 16; PTR and Forever 15 to 23). An unavailable account bank adds nothing.
- [ ] `includeReagentBank` adds nothing, because no supported client has a reagent bank. VERIFIED for Retail and PTR, INFERRED for the others.
- [ ] `includeUses` gives the sum of the [charges that are left](item-use.md#stack) only if the count is above zero, the item does not stack and its last charge destroys it (negative `ItemEffect.Charges`). All other items keep their count. VERIFIED for Retail and PTR, INFERRED for the others.
- [ ] INFERRED: the charge sum reads carried items only. Such an item only in the bank gives 0 with `includeBank` and `includeUses`.
- [ ] `GetInventoryItemCount("player", slot)` gives 0 for an equipped ordinary bag, whatever it holds, so a bag button shows no number (clean room 726: VERIFIED for Retail, INFERRED for Forever). A quiver, an ammo pouch and a soul bag give the sum of the stacks inside, another item its own stack, an empty slot 1, and a slot that does not exist gives no value (VERIFIED for Retail and Forever, INFERRED for the others). For another unit it gives 0, because the simulator has no items of other units.

## Known gaps

- UNKNOWN: a use-spell field of the item can change the native `includeUses` result.
- An item on the cursor stays in its slot and counts. INFERRED (clean room 172).

## Consumers

- `ItemUtil.GetCraftingReagentCount`: bank, reagent bank, and account bank unless `characterInventoryOnly`.
- `MerchantFrame.lua` item costs: reagent bank only.
- `Blizzard_Contribution.lua`: bank, uses and reagent bank.
- `UIPanelTemplates.lua`, `Blizzard_ItemUpgradeUI.lua`, `TabardFrame.lua`: `includeBank`.

## Implementation inventory

- `src/c_api/item_count.rs`: places, flags and the sum.
- `crates/sim-inventory/src/lib.rs`: `modern_bank_type`.
- `crates/sim-base/src/c_api/item_spell/item_charges.rs`: the charges of an owned item.

## Tests

- `tests/item_count.rs`. Not run yet.
