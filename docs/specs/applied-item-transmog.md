# Applied item transmog

`C_Item.GetAppliedItemTransmogInfo` exposes supplied appearance modifiers for an individual equipped or bag item. Retail declaration: `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua:240`; PTR declaration: the same file at line 262; Mists: line 141. The Blizzard consumer is `Blizzard_TransmogShared/Blizzard_TransmogShared.lua:239`.

## What it must do

- [ ] For a present modeled item, publish appearance, secondary appearance and illusion IDs with `ItemTransmogInfoMixin` methods. Absent supplied modifiers default to zero; this is inferred from the local 70688 evidence.
- [ ] `GetBaseItemTransmogInfo` gives the look of the item itself: the same source as `C_TransmogCollection.GetItemInfo`, 0 without a look.
- [ ] `GetCurrentItemTransmogInfo` gives the look that the item shows: the changed appearance, or that of the item itself (INFERRED). `DressUpItemLocation` opens the dressing room with it.
- [ ] Preserve supplied modifiers across equipment, cursor, and bag moves, including swaps and stack splits.
- [ ] Reject invalid required item-location arguments.

## How it works

- Inventory movement: `src/c_api/container_inventory.rs`.

## Implementation inventory

- `crates/sim-housing/src/c_api/applied_item_transmog.rs`: query and result publication.
- `crates/sim-inventory/src/lib.rs`: per-item supplied state.
- `crates/sim-base/src/lua_api/state_types/runtime.rs`: cursor payload.

## Tests asserting this spec

- `tests/startup_collection_regressions.rs`: Blizzard consumer, distinct supplied items and cursor swap.
- `tests/mists_applied_item_transmog.rs`: Mists consumer.

## Known gaps (current cycle)

- [ ] Empty-slot publication and the native record-kind rejection need end-to-end native evidence. The 70688 and corrected 12.1.7 evidence do not establish an unconditional empty-slot result.

## Out of scope

- The unknown native flagged-modifier selection and event lifecycle.
