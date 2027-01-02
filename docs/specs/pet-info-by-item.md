# Pet information by item

Retail 12.1.5, PTR 12.1.7 and Forever 1.60.1 expose `C_PetJournal.GetPetInfoByItemID`, which identifies a pet
learned by an item and supplies its species data to the selected PlayerChoice reward consumer.

Neither pinned `Blizzard_APIDocumentationGenerated` cache declares it:
`PetJournalInfoDocumentation.lua` lists `GetPetInfoTableBySpeciesID` (`:166`) immediately followed
by `GetPetLoadOutInfo` (`:182`) in both profiles. The published contract therefore comes from the
pinned consumers:

- `Blizzard_PlayerChoice/Blizzard_PlayerChoiceOptionBase.lua:691` — calls it unguarded from
  `PlayerChoiceBaseOptionItemRewardMixin:IsDressupReward` and uses the truthiness of the result.
- `Blizzard_UIPanels_Game/Mainline/DressUpFrames.lua:178` — reads 13 positions, using creatureID
  (4), displayID (12) and speciesID (13).
- `Blizzard_SharedXML/LinkUtil.lua:127` (PTR only) — reads displayID from position 12.

## What it must do

- [x] INFERRED (R88h253): Retail owned and unowned Journal metadata uses matching source, description, tradable and unique values from the existing species-linked item catalog when its rows agree. Instance name, level and favorite state are unchanged; VERIFIED Retail 70688 flags: tradable iff mask 16 clear, unique iff mask 64 set, obtainable iff mask 32 clear. The existing generated item catalog applies these masks and chooses the first nonzero display at the lowest OrderIndex; ties remain UNKNOWN.

- [x] VERIFIED Retail 70688 / Forever 70707: ordinary unowned tradability uses primary species bit 4; owned tradability first rejects instance bits 2, 3, 9 and 10, otherwise looks up the separate secondary species key and tests its bit 4. Missing secondary row is false. Unique independently tests the primary bit 6. INFERRED simulator inputs: absent raw flags retain previous scenario/catalog values; no live instance or Forever flags for 39/40 are established.

- [ ] Accept a number or numeric string, ignore extra arguments, truncate to a signed 32-bit integer, and report the WM78 usage or overflow error for invalid input.
- [ ] Return no values for zero, unknown, non-pet, and otherwise unmatched item IDs.
- [ ] Return the 13-position WM78 species tuple for a matched item, including nil icon, name, or display positions where the source data requires them.
- [ ] Derive matches from ItemSparse, ItemXItemEffect, ItemEffect, SpellEffect, SummonProperties, and BattlePetSpecies using WM78 and WM78b. Do not select a winner for competing difficulty rows.
- [x] Expose the same contract on Retail and PTR, where the pinned sources call the same namespace member.
- [x] Allow the unmodified PlayerChoice item reward consumer to distinguish a pet item from a non-pet item.

- [x] VERIFIED Forever 70707 ordinary owned-pet result counts: 18 when species exists, seven without species; the not-found path returns zero under the requested simulator contract (native handoff UNKNOWN). The two base text fields for species 39 and 40 are empty; original Classic portrait hover does not open for empty or absent source. INFERRED: a zero modeled species key denotes the missing-species path; unimported species values remain scenario inputs.

## How it works

- The catalog is profile-selected generated data. An `include_str!` cfg in
  `crates/sim-housing/src/c_api/c_pet_item.rs` embeds `data/blizzard/pet-item-catalog/ptr.json` when the `client-ptr` feature
  is enabled, `wowforever.json` for `client-wowforever` and `data/blizzard/pet-item-catalog/retail.json`
  otherwise, so each profile answers from the
  build its pinned UI cache was taken from.
- [C API and Lua boundary](../lua-api.md)

## Implementation inventory

- `tools/generate_pet_item_catalog.py --build <build>` — derives the item-to-species data from a
  labelled DB2 CSV export and records that label in the provenance.
- `data/blizzard/pet-item-catalog/retail.json` and `retail.provenance.json` — 12.1.5.70391 export, 1636
  records, input hashes, and unresolved display IDs.
- `data/blizzard/pet-item-catalog/ptr.json` and `ptr.provenance.json` — 12.1.7.70493 export, 1645 records,
  same inputs regenerated from the 70493 tables. It adds 9 item ids (283375, 283378, 284094,
  284103, 286652-286655, 286661), removes none, and changes 3 records: item 277270 renames
  `Kirin Tor Kitty` to `Bewitching Familiar` with a new source line, and items 274923 and 275020
  change description text. `output_sha256` is `ad18acfe...9009397014`.
- `data/blizzard/pet-item-catalog/wowforever.json` and `wowforever.provenance.json` — 1.60.1.70707 export, 95
  records.
- `crates/sim-housing/src/c_api/c_pet_item.rs` — namespace registration, profile-selected catalog,
  argument parsing, and tuple projection.

## Tests asserting this spec

- `tests/modern_retail_functions.rs::forever_has_pet_items_but_no_pet_battles` — Forever item 8485.
- `tests/mount_item_player_choice.rs` — original consumer, non-pet control, tuple, and argument checks.
- `tests/mount_item_player_choice.rs::pet_item_catalog_answers_from_pinned_retail_build` — Retail keeps the 70391 name and source for item 277270 and has no record for 283375.
- `tests/mount_item_player_choice.rs::pet_item_catalog_answers_from_pinned_ptr_build` — PTR answers 277270 as `Bewitching Familiar` with the 70493 source line and resolves the 70493-only item 283375.

## Known gaps (current cycle)

- [ ] Equal lowest `OrderIndex` rows with distinct display IDs have an unknown winner. The 70391 export has no affected pet items. The generator records any future cases; the simulator returns no values for them rather than choosing an invented display.
- [ ] EMULATED: SpellName record presence backs the native spell-presence check; their equivalence is unverified. A failed check does not resume at a later item-effect slot.
- [ ] Live item-cache request completion and event timing are unknown.
- [ ] Secret-value and restriction behavior is unknown.
- [ ] Native evidence is build 70688; the generated source data is 70391 (Retail) and 70493 (PTR) and is not claimed to be identical.
- [ ] The Retail provenance labels are updated from the existing 12.1.5.70391 record; its nine input CSVs are not in the repository, so only the PTR catalog was regenerated in this cycle.

## Out of scope

No simulated cache-request lifecycle, native event timing, or cross-profile publication beyond the
Retail and PTR caches whose consumers call this member.
