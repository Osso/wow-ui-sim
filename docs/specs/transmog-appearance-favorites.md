# Transmog appearance favorites

Retail and Forever expose one mutable, simulator-local set of favorite visual IDs. Native account persistence and eligibility rules are not established (INFERRED from the documented selectors and original wardrobe callback).

## What it must do

- [ ] `SetIsAppearanceFavorite(appearanceID, isFavorite)` adds or removes that visual ID without changing another visual ID.
- [ ] `GetIsAppearanceFavorite` and `HasFavorites` observe the same set, including the empty set.
- [ ] `A_Admin.SetCollectionObservation` can replace the initial set.

## How it works

- [Collection observations](../admin-api/scenario-observations.md)
- [Wardrobe investigation](../wiki/investigations/appearances-wardrobe-api.md)

## Implementation inventory

- `src/c_api/scenario_observations/collection_observation.rs` — visual identity, query and mutation.

## Tests asserting this spec

- `tests/api_gaps_33_collections.rs::confirmed_wardrobe_favorites_mutate_the_collection` — original `TransmogUtil.ToggleFavorite` in `Blizzard_TransmogShared.lua:451–474`.

## Known gaps (current cycle)

- [ ] Native eligibility and exact event timing are unknown.

## Out of scope

- Account persistence and wardrobe confirmation policy.
