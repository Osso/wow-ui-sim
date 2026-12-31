# Equipped profession-bag classification

VERIFIED (relayed `private-blocked-backlog` and `private-keep-models-89` answers): Retail and Forever register `IsInventoryItemProfessionBag`. VERIFIED (published API lists): Mists, Era and Anniversary have it too; Wrath has not.

## What it must do

- [ ] INFERRED: the signature is exactly `(unit: string, slot: int)`.
- [ ] INFERRED: a present bag returns exactly one boolean. For the player, `professionBagItemIds` supplies the IDs that return true; other bags return false.
- [ ] INFERRED: an empty slot, an unresolvable unit, a non-bag item or an item of kind other than `0x12` returns zero Lua values. Supplying an ID must not override kind.
- [ ] INFERRED: map kind to `INVTYPE_BAG` in the shared inventory-type data. An unresolved item does not establish bag kind.
- [ ] Every client but Wrath uses the same model.

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — [host input](../admin-api/scenario-observations.md#client-and-player-global-observations) and query.
- `src/lua_api/globals/inventory_probes.rs` — equipped identity.

## Tests asserting this spec

- `tests/empty_profession_bag_filter_consumer.rs` — Retail `ContainerFrame_CanContainerUseFilterMenu`.
- `tests/classic_bags_bank.rs` — tooltip of the bag button on Mists, Era and Anniversary.
- `tests/keep_models_89.rs` — direct return counts, invalid unit, kind filtering and original Forever filter-menu policy.

## Known gaps

- UNKNOWN: native profession category calculation and inspectable non-player inventories. The supplied classification is not evidence of the native calculation.
