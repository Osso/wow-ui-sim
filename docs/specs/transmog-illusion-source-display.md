# Transmog illusion source display

Retail and Forever expose the documented illusion source record and independently supplied display strings. The lookup convention is INFERRED from the selected `RenownRewardUtil` and tooltip consumers, which pass a source ID.

## What it must do

- [ ] `GetIllusionInfo(sourceID)` returns the six documented fields for the matching supplied illusion, not its visual ID or category.
- [ ] `GetIllusionStrings(sourceID)` returns the associated name, hyperlink and optional source text. Unknown source IDs return no values.

## How it works

- [Collection observations](../admin-api/scenario-observations.md)
- [Wardrobe investigation](../wiki/investigations/appearances-wardrobe-api.md)

## Implementation inventory

- `src/c_api/collection_observation/collection_illusion.rs` — keyed source and string queries.
- `src/c_api/c_transmog_collection/illusion_info.rs` — common documented record projection.

## Tests asserting this spec

- `tests/api_gaps_33_collections.rs::renown_reward_illusion_uses_the_matching_source` uses `Blizzard_FrameXMLUtil/RenownRewardUtil.lua:47–52`.

## Known gaps (current cycle)

- [ ] The native illusion catalog and native link generation are not imported.

## Out of scope

- 3D display and transmog purchases.
