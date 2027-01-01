# Ammo slot

Game rule 177 (`EnableAmmoSystem`) turns the ammo system on. Evidence: clean room answer 403 for Forever 1.60.1.70707. PTR has the same rule in its table and starts without it; its behavior is INFERRED from Forever.

## What it must do

- [ ] `C_PaperDollInfo.AmmoNeeded()` returns one boolean: true only when rule 177 is active with a nonzero value. It reads no class, weapon or level (VERIFIED).
- [ ] `GetInventoryItemID`, `GetInventoryItemCount` and `GetInventoryItemTexture` accept slot 0 only with rule 177. Without it they return no values (VERIFIED).
- [ ] Without ammo, the player has ID 0, count 1 and no texture (VERIFIED).
- [ ] With ammo, the player has the item ID, the number of pieces of this item and its texture. A count of 0 gives no texture (VERIFIED). INFERRED: the count is of the carried pieces, without the bank.
- [ ] The texture of slot 0 is nil for another unit (VERIFIED).
- [ ] The tooltip of slot 0 shows the item only when ammo is set and the count is not 0 (VERIFIED).
- [ ] Ammo is a choice of an item, not a worn item: it does not add to the item count. `A_Admin.EquipItem(0, itemID)` sets it and `A_Admin.UnequipItem(0)` removes it. Both send `UNIT_INVENTORY_CHANGED` (INFERRED from the stock character window).
- [ ] Forever starts with rule 177 on (see [game rule values](game-rule-values.md)) and without ammo.
- [ ] This model is for PTR and Forever. The other clients store the item of slot 0 with the worn items: it adds one to the item count, and `GetInventoryItemID` gives nil for slot 0.

`UnitUsesAmmo` has its own [class rule](forever-character-remaining-stats.md).

## Implementation inventory

- `src/c_api/ammo_slot.rs`: rule 177, slot 0 and `AmmoNeeded`.
- `src/lua_api/globals/inventory_probes.rs`: the three item queries.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs`: the tooltip.
- `crates/sim-items/src/lua_api/globals/admin_equipment.rs`: the host input.

## Tests asserting this spec

- `tests/wowforever_inventory_slots.rs`: `forever_ammo_slot_setup_follows_rule_177`, `forever_slot_zero_reads_the_ammo_of_the_player_with_rule_177`, `the_character_window_shows_the_ammo_slot_only_to_classes_that_use_ammo`
- `tests/ptr_tooltip_residue.rs`: `ammo_slot_zero_needs_rule_177`
- `tests/ammo_needed.rs`: the original XML slot follows rule 177 (PTR, Forever)
- `tests/inventory_probes.rs`: `supplied_ammo_counts_as_a_worn_item` (Mists, Era, Anniversary, Wrath)

## Known gaps

- [ ] One map type rejects slot 0 before the rule. UNKNOWN: which maps have this type.
- [ ] UNKNOWN: the event of the client when the ammo count changes.
- [ ] UNKNOWN: the ID and the count of slot 0 for another unit. The model gives nil and 0.
- [ ] The other item queries (link, quality, cooldown) do not read the ammo.
- [ ] A click on ammo in a bag does not set it.
