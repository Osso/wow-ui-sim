# Transmog set relations

The `C_TransmogSets` relation queries of every client except Wrath and `C_Transmog.GetAllSetAppearancesByID` read the supplied set catalog. This extends the existing [transmog filter state](transmog-sets-filter-state.md). Native details marked inferred await R88cs evidence.

## What it must do

- [x] Project supplied base and variant records through the Retail and Forever `WardrobeSetsDataProviderMixin` consumer; distinct sets retain distinct primary appearances.
- [ ] INFERRED (R88cs pending): return catalog-backed base-set, usable-set, primary-appearance, collection, slot-source and complete appearance-item relations.
- [ ] INFERRED (R88cs pending): treat a valid, collected set as usable and a base as collected when its base or a variant is collected.
- [x] Return each slot source with its source ID and visual ID from the supplied appearance record (VERIFIED declaration: Retail `AppearanceSourceDocumentation.lua:10–11`; the original set-slot hover uses both).
- [x] Accept catalog data through `A_Admin.SetTransmogSetCatalog` without direct test-state writes or Lua API replacement.
- [x] Era and Anniversary publish the members that Mists publishes, on the same functions and model. wowless lists the same `C_TransmogSets` members for `wow_classic`, `wow_classic_era` and `wow_anniversary`.
- [x] Every client except Wrath publishes `GetSourceIDsForSlot`, `IsNewSource` and `ClearNewSource`; no client publishes `C_TransmogSets.GetAllSetAppearancesByID`.
- [x] On Era and Anniversary the catalog starts empty. VERIFIED: Wago has `ItemModifiedAppearance` for builds 1.15.9.70003 and 2.5.6.71321, but answers "Table not found" for `TransmogSet` and `TransmogSetItem`; Mists 5.5.4.70268 has 701 sets. INFERRED: these clients have no set, so the queries return empty results.

- [x] `C_Transmog.GetSlotForInventoryType` takes `Enum.InventoryType + 1` and returns an inventory slot counted from 1, or 0 for no slot (answer 462: VERIFIED argument and table for Retail, PTR and Forever; INFERRED for Thrown = 0 and for the other clients).
- [x] INFERRED: `invType` of an appearance source row is `Enum.InventoryType + 1`, and `EJ_GetInvTypeSortOrder` takes that number; the original callers pass `sourceInfo.invType` unchanged. `ROW_INVENTORY_TYPE_OFFSET` is the only place of the offset.
- [x] INFERRED: the slot of `GetSourcesForSlot`, `GetSourceIDsForSlot` and `SetHasNewSourcesForSlot` in `C_TransmogSets` is that inventory slot. `C_TransmogOutfitInfo.GetSourceIDsForSlot` and `SetOutfitToSet` convert it to the outfit slot.

## How it works

- [Wardrobe API investigation](../wiki/investigations/appearances-wardrobe-api.md)

## Implementation inventory

- `src/c_api/c_transmog_sets.rs` — profile-gated query publication.
- `src/c_api/c_transmog_sets/catalog.rs` — catalog relation projections and admin input.
- `src/lua_api/globals/admin.rs` — registers the catalog input on `A_Admin`.
- `src/lua_api/workarounds/temporary/transmog_sets_defaults.rs` — defaults for Wrath.

## Tests asserting this spec

- `tests/blizzard_transmog_shared_loads.rs` — the loaded Blizzard shared provider reads two supplied set records.
- `tests/c_transmog_heirloom_api.rs` — empty catalog of the Classic clients; Era and Anniversary with a supplied catalog.

- `tests/transmog_inventory_slot_consumer.rs` — the original set item `OnEnter` gets the inventory slot of eight inventory types.
- `tests/transmog_outfit_catalog_inputs.rs` — an outfit reads and imports the head source of a set.

## Known gaps (current cycle)

- [ ] Native behavior for relation edge cases is pending R88cs; these outputs remain INFERRED.
- [ ] Supplied tests do not exercise every relation getter through a live Wardrobe or Transmog UI action.

- [x] INFERRED: a source has one "new" mark. `C_TransmogCollection`, `IsNewSource` and the set queries read it, and each clear function removes it for all of them.

## Out of scope

Authoritative game set inventory, native catalog defaults, filter behavior, and relation changes outside the supplied model.
