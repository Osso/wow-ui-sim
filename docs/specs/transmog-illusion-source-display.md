# Transmog illusion source display

Retail and Forever expose the documented illusion source record and independently supplied display strings. The lookup convention is INFERRED from the selected `RenownRewardUtil` and tooltip consumers, which pass a source ID.

## What it must do

- [x] `GetIllusionInfo(sourceID)` returns the six documented fields for the matching supplied illusion, not its visual ID or category.
- [x] `GetIllusionStrings(sourceID)` returns the associated name, hyperlink and optional source text. Unknown source IDs return no values.
- [x] The shipped character on Retail and PTR has the 93 illusions of the client tables `TransmogIllusion` and `SpellItemEnchantment`, equal on both clients. The source ID is the enchantment ID, the visual ID is `ItemVisual`, the source text is the failure text of the unlock condition.
- [x] An illusion without an unlock condition is collected. INFERRED: no other illusion is, because the character has not unlocked one.
- [x] INFERRED from the rows: bit 1 of `Flags` leaves an illusion out of `GetIllusions` until it is collected; bit 8 is `isHideVisual` ("Hide Weapon Enchant").
- [x] `IsSpellItemEnchantmentHiddenVisual` is true for a hide-visual illusion.
- [x] `IsAppearanceHiddenVisual(sourceID)` is true for the sources of the items "Hidden Helm", "Hidden Cloak" and so on, one for each armor slot. INFERRED: "Hidden Cloak" 108785 and "Hidden Boots" 287416, second items of their slot, are left out.
- [x] `GetIllusionDefaultIMAIDForCollectionType` gives a weapon source of the category, which the illusion model shows when the slot has no appearance. INFERRED: the first source of the category.

## How it works

- [Collection observations](../admin-api/scenario-observations.md)
- [Wardrobe investigation](../wiki/investigations/appearances-wardrobe-api.md)

## Implementation inventory

- `src/c_api/collection_observation/collection_illusion.rs` — keyed source and string queries.
- `src/c_api/c_transmog_collection/illusion_info.rs` — common documented record projection.
- `src/c_api/c_transmog_collection/illusion_catalog.rs`, `data/blizzard/illusions.tsv`, `tools/gen_illusions.py` — client rows.

## Tests asserting this spec

- `tests/api_gaps_33_collections.rs::renown_reward_illusion_uses_the_matching_source` uses `Blizzard_FrameXMLUtil/RenownRewardUtil.lua:47–52`.
- `tests/startup_collection_regressions.rs::startup_wardrobe_lists_the_weapon_illusions_of_the_client` — the stock Wardrobe shows them.

## Known gaps (current cycle)

- [ ] The color of the illusion link is INFERRED; only its type `transmogillusion` comes from the stock files.
- [ ] Forever, Mists, Era and Anniversary have no illusion table and no default rows.

## Out of scope

- 3D display and transmog purchases.
