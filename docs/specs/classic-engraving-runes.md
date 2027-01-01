# Engraving runes of Mists, Era and Anniversary

`C_Engraving` answers the stock engraving window (`Blizzard_EngravingUI`) from one supplied rune catalog. Declarations: `EngravingInfoDocumentation.lua` of the three clients, identical names. [Availability](era-engraving-availability.md) and the [bag and settings inputs](mists-engraving-inputs.md) have their own contracts.

## What it must do

- [ ] Publish all 26 declared functions on Mists, Era and Anniversary, and none on the other profiles.
- [ ] Start with an empty catalog: lists are empty, `GetExclusiveCategoryFilter` returns nil, `GetNumRunesKnown` returns 0, 0, and the window shows its empty text.
- [ ] Take runes from `A_Admin` ([inputs](../admin-api/engraving.md)); the stock window lists the known ones under one header per category.
- [ ] `GetRuneCategories(shouldFilter, ownedOnly)`: the `InventoryType` values of the runes, ascending. `ownedOnly` keeps known runes. `shouldFilter` applies the exclusive, equipped and search filters. A collapsed category stays in the list.
- [ ] `GetRunesForCategory(category, ownedOnly)`: the runes of the category that pass the filters, in supply order; none for a collapsed category.
- [ ] `CategoryFilter` functions collapse categories. The exclusive filter shows one category. The equipped filter keeps equipped runes. The search filter is a case-insensitive part of the name.
- [ ] `GetNumRunesKnown(equipmentSlot?)`: known and total runes of the `InventoryType`, or of the catalog.
- [ ] `IsKnownRuneSpell` reads `learnedAbilitySpellIDs` of known runes. `IsRuneEquipped` reads the rune's equipped flag. `IsEquipmentSlotEngravable` and `GetRuneForEquipmentSlot` take an inventory slot ID.
- [ ] `CastRune` of a known rune makes it the current cast and fires `ENGRAVING_TARGETING_MODE_CHANGED(true)`; an unknown rune does nothing.
- [ ] `GameTooltip:SetEngravingRune` shows the rune name.

## How it works

State: `EngravingInputs` (`crates/sim-base/src/lua_api/state_types/data/engraving_inputs.rs`). Filter rules, slot mapping, ordering and tooltip content are INFERRED from the callers; native behaviour is UNKNOWN.

## Implementation inventory

- `crates/sim-items/src/c_api/c_engraving.rs` — publication, availability, mode, bag slot inputs, rune tables.
- `crates/sim-items/src/c_api/c_engraving/catalog.rs` — lists, filters, counts, rune queries, `CastRune`.
- `crates/sim-items/src/c_api/c_engraving/admin.rs` — `A_Admin` inputs.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/engraving.rs` — `SetEngravingRune`.

## Tests asserting this spec

- `tests/classic_engraving.rs` — stock window empty and filled, filters, rune queries, casting, tooltip.

## Known gaps (current cycle)

- Not yet built or run.
- Applying a cast rune to an item is not modeled, so nothing ends rune targeting.
- `A_Admin.SetEngravingRune` fires no event; an open window shows the change at its next refresh.
- A ring rune answers both finger slots.
- The [bag slot queries](mists-engraving-inputs.md) answer from the bag model; no bag item carries a rune.
- Mists loads the window only by `LoadAddOn`: its TOC limits the paper doll that opens it to Vanilla.
