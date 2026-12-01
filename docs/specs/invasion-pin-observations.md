# Invasion pin observations

Both pins declare `C_InvasionInfo.GetInvasionInfo` and `GetInvasionTimeLeft` in `InvasionInfoDocumentation.lua:36,52`. The Mainline SharedMapDataProviders TOC selects `InvasionDataProvider.xml:3`; the selected World Map adds that provider at `Blizzard_WorldMap.lua:197` (Retail) and `:207` (Forever). Its original pin and tooltip read details at `InvasionDataProvider.lua:28,45–63`.

## What it must do

- [ ] The original pin inherits `enableMouseMotion="true"` from `BaseMapPoiPinTemplate`, which lets MapCanvas install its hover callbacks without enabling clicks.
- [ ] Map membership is separate from details. `A_Admin.SetQuestMapSnapshot` accepts `invasionDetails` keyed by invasion ID, with name, normalized X/Y, atlas name, optional reward quest ID, and optional nonnegative whole `secondsLeft`.
- [ ] **INFERRED (R88h146):** The detail getter publishes one fresh record with Vector2D position, or zero values on a miss. Missing timer data returns one nil.
- [ ] The timer returns whole minutes by truncating the supplied whole seconds divided by 60. **VERIFIED (R88h146):** this division occurs in native Retail 70688 and Forever 70707. Its use in Retail 70783 is **INFERRED**.

## Implementation inventory

- `src/c_api/quest_map_observations/invasion.rs` — map membership and pin details, with separate timer projection.

## Tests asserting this spec

- `tests/api_gaps_47_consumers.rs` — two maps, different pin identities and positions, and different tooltip names and minutes.

## Out of scope

Server population, native eligibility and hierarchy lookup, expiry and clock source. See also [world map inputs](world-map-api-inputs.md).
