# Transmog source policy

Retail and Forever use the actual source catalog with explicit host-supplied account, player, and appearance restrictions. The behavior is INFERRED; this is not a native eligibility algorithm.

## What it must do

- [ ] `C_Transmog.GetItemIDForSource(sourceID)` resolves the item ID from the existing source record, or nil when no item identity is available (INFERRED R88h117; both TransmogDocumentation.lua:56–67).
- [ ] `GetCategoryForItem(sourceID)` returns the corresponding source category, or no values for an unknown source.
- [ ] `PlayerCanCollectSource` and `AccountCanCollectSource` distinguish known source data from the independently supplied eligibility policy. INFERRED: without a supplied player policy a known source has no conditions, so the player can collect it.
- [ ] INFERRED: `PlayerKnowsSource` returns `sourceIsKnown` of the supplied details, or the collected state of the source without them. Consumer: the dressing room slot tooltip (`DressUpFrames.lua`, state "uncollected").
- [ ] `GetAppearanceInfoBySource` returns the documented record for a known source with supplied restrictions. Appearance identity, collection state and source count come from the existing catalog. A source without supplied restrictions has no conditions.

## How it works

- [Collection observations](../admin-api/scenario-observations.md)
- [Wardrobe investigation](../wiki/investigations/appearances-wardrobe-api.md)

## Implementation inventory

- `src/c_api/collection_observation/collection_source.rs` — source selection and detail projection.
- `src/c_api/c_transmog_collection.rs` — shared player collectability query.

## Tests asserting this spec

- `tests/api_gaps_33_collections.rs::original_preferred_source_uses_collection_policy` — original `CollectionWardrobeUtil.GetPreferredSourceID` in `Blizzard_FrameXMLUtil/CollectionsUtil.lua:399–440`.

- `tests/api_gaps_40_consumers.rs::renown_reward_resolves_item_from_transmog_source` — original renown reward utility projects two source records into distinct item names.

- `tests/api_gaps_33_collections.rs::source_without_supplied_policy_has_no_conditions` and `tests/c_transmog_heirloom_api.rs::player_knows_exactly_the_collected_sources`.

## Known gaps (current cycle)

- [ ] Native sources, restrictions and account eligibility are not imported.

## Out of scope

- Account-wide acquisition and native restriction evaluation.
