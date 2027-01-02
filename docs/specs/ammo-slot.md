# Ammo slot

Game rule 177 (`EnableAmmoSystem`) turns the ammo system on. Evidence: clean room answer 403 for Forever 1.60.1.70707. PTR has the same rule in its table and starts without it; its behavior is INFERRED from Forever.

## What it must do

- [ ] `C_PaperDollInfo.AmmoNeeded()` returns one boolean: true only when rule 177 is active with a nonzero value. It reads no class, weapon or level (VERIFIED).
- [ ] `GetInventoryItemID`, `GetInventoryItemCount` and `GetInventoryItemTexture` accept slot 0 only with rule 177. Without it they return no values (VERIFIED).
- [ ] Without ammo, the player has ID 0, count 1 and no texture (VERIFIED).
- [ ] With ammo, the player has the item ID, the number of pieces of this item and its texture. A count of 0 gives no texture (VERIFIED). INFERRED: the count is of the carried pieces, without the bank.
- [ ] The texture of slot 0 is nil for another unit (VERIFIED).
- [ ] The tooltip of slot 0 shows the item only when ammo is set and the count is not 0 (VERIFIED).
- [ ] `GetInventoryItemLink` gives no values for slot 0. `GetInventoryItemQuality` gives the quality of the ammo, also with a count of 0, and nil without ammo. `GetInventoryItemCooldown` gives `0, 0, 0, false`. Without rule 177 the three give no values (VERIFIED, answer 703).
- [ ] The use of a projectile in a bag makes it the ammo. The client tests only the lock of the bag item (VERIFIED, answer 703). Simulator policy: the server accepts each projectile.
- [ ] `PickupInventoryItem(0)` and `EquipCursorItem(0)` with a projectile of a bag on the cursor make it the ammo, clear the cursor and unlock the stack, which stays in its bag (VERIFIED, answer 703).
- [ ] `PickupInventoryItem(0)` with an empty cursor puts the ammo on the cursor as an item ID without a stack, and the player has no ammo then. With a count of 0 or without ammo it does nothing (VERIFIED, answer 703). INFERRED: a second click puts the ammo back.
- [ ] `C_PaperDollInfo.CursorCanGoInSlot(0)` is true for a projectile and for the ammo on the cursor (VERIFIED, answer 703). `UseInventoryItem(0)` does nothing (VERIFIED, answer 703).
- [ ] Ammo is a choice of an item, not a worn item: it does not add to the item count. `A_Admin.EquipItem(0, itemID)` sets it and `A_Admin.UnequipItem(0)` removes it. Each change sends `UNIT_INVENTORY_CHANGED` for the player (VERIFIED, answer 703).
- [ ] Forever starts with rule 177 on (see [game rule values](game-rule-values.md)) and without ammo.
- [ ] This model is for PTR and Forever. The other clients store the item of slot 0 with the worn items: it adds one to the item count, and `GetInventoryItemID` gives nil for slot 0.

`UnitUsesAmmo` has its own [class rule](forever-character-remaining-stats.md).

## Implementation inventory

- `crates/sim-base/src/c_api/ammo_slot.rs`: rule 177, slot 0 and the clicks; `crates/sim-system/src/c_api/ammo_slot.rs`: `AmmoNeeded`.
- `src/c_api/container_inventory.rs`, `crates/sim-items/src/c_api/item_spell/item_equip.rs`: the calls of the clicks.
- `crates/sim-combat/src/lua_api/globals/cooldown_probes.rs`: the cooldown.
- `crates/sim-items/src/lua_api/globals/inventory_probes.rs`: the other item queries.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs`: the tooltip.
- `crates/sim-items/src/lua_api/globals/admin_equipment.rs`: the host input.

## Tests asserting this spec

- `tests/wowforever_inventory_slots.rs`: `forever_ammo_slot_setup_follows_rule_177`, `forever_slot_zero_reads_the_ammo_of_the_player_with_rule_177`, `forever_clicks_select_and_pick_up_the_ammo_without_its_stack`, `the_character_window_shows_the_ammo_slot_only_to_classes_that_use_ammo`
- `tests/ptr_tooltip_residue.rs`: `ammo_slot_zero_needs_rule_177`
- `tests/ammo_needed.rs`: the original XML slot follows rule 177 (PTR, Forever)
- `tests/inventory_probes.rs`: `supplied_ammo_counts_as_a_worn_item` (Mists, Era, Anniversary, Wrath)

## Known gaps

- [ ] One map type rejects slot 0 before the rule. UNKNOWN: which maps have this type.
- [ ] UNKNOWN: the event of the client when the ammo count changes.
- [ ] UNKNOWN: the ID and the count of slot 0 for another unit. The model gives nil and 0.
- [ ] UNKNOWN: which projectiles the server refuses, and with which message.
- [ ] UNKNOWN: what `GetCursorInfo` gives for the ammo on the cursor. The model gives no values.
