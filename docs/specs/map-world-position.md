# Map world-position conversion

`C_Map.GetWorldPosFromMapPos` and `C_Map.GetMapPosFromWorldPos` convert between a UI-map point and a world position by using the `UiMapAssignment` rows of the client. The rules are **VERIFIED** for Retail and Mists (clean-room answers 151 and 153) and **INFERRED** for the other clients, except where a line has its own label.

## What it must do

### Map to world

- [x] **VERIFIED (Retail 12.1.5.70688):** accept a numeric UI-map ID in signed 32-bit range and truncate fractions toward zero. Accept a plain table with readable numeric `x` and `y` fields.
- [x] **VERIFIED:** include this byte-exact argument Usage string: `Usage: local continentID, worldPosition = C_Map.GetWorldPosFromMapPos(uiMapID, mapPosition)`.
- [x] Return two values after a successful conversion (**VERIFIED**) and zero values without a usable result (**INFERRED**, answer 153).
- [x] **VERIFIED:** select the eligible containing assignment nearest the point to its UI-rectangle center. If none contains the point, select the nearest-center outside candidate. Keep the first visited row on a tie.
- [x] **VERIFIED:** include rectangle edges, reject a row when either UI span is below single-precision epsilon, do not require coordinates in `[0,1]`, and do not clamp the transform.
- [x] **VERIFIED (answer 153):** map Y controls world X, blending `Region_3` toward `Region_0`; map X controls world Y, blending `Region_4` toward `Region_1`. The simulator calculates in single precision (**INFERRED** for this direction).
- [x] **VERIFIED (R88x):** a nonnegative `MapID` is the returned map number. For a negative `MapID`, look up the assignment's `AreaID` in `AreaTable`; skip the assignment if the lookup fails. After a successful lookup, accept the unsigned-16 value, including zero.
- [x] **INFERRED (R88x and the 12.1.5.70783 DBD):** the native unsigned-16 result maps to the `ContinentID` column. The generated Rust field is named `continent_id`.
- [x] **INFERRED (R88x plus the complete 12.1.5.70783 export):** UI maps 1408 and 2311 reference AreaID 0, but AreaTable has no ID 0 row. Their negative assignments therefore have no resolved map number under the verified skip rule. This conflicts with treating those maps as successful conversions.
- [x] **VERIFIED (simulator HBD-style probe at source SHA `0e9b548b1d6e92939ccc3f4e84d48157ef3c89c3`):** the catalog-derived no-world Zone set below map 3000 is 997, 1158, 1408, 1523, 2107, and 2311. The four requested no-row zones are 997, 1158, 1523, and 2107; maps 1408 and 2311 each have only an unresolved negative assignment with AreaID 0. The four-only target conflicts with the complete 70783 table and the verified skip-on-lookup-failure rule.

### World to map

- [x] **VERIFIED (Retail 12.1.5.70688):** accept a numeric continent ID and optional override UI-map ID in signed 32-bit range, truncating fractions toward zero. An absent or nil override is equivalent to zero. Accept a plain table with readable numeric `x` and `y` fields.
- [x] **VERIFIED:** include this byte-exact argument Usage string: `Usage: local uiMapID, mapPosition = C_Map.GetMapPosFromWorldPos(continentID, worldPosition [, overrideUiMapID])`.
- [x] **VERIFIED:** choose between the rows of the world map with the comparison of [map art data](map-art-data.md), without height, area or WMO input. UI-map types 0 and 1, systems above 3 and maps of another system are no candidates.
- [x] **INFERRED:** the rows of the world map include rows that also have an `AreaID`. An area rejects a row only when the caller gives an area (answer 151), and this caller gives none.
- [x] **VERIFIED:** when no region contains the position, compare the squared XY penalty. An axis counts `low - p` below the region and `p - low` above it. Keep the winner; do not try another row.
- [x] **VERIFIED:** project into the UI rectangle of the winner in single precision, with both axes reversed and swapped. A world span of at most 2^-23 gives the fraction 0.5. Extrapolate outside the region; do not clamp.
- [x] **VERIFIED:** return the UI map of the winner. No parent map replaces it.
- [x] **VERIFIED:** an override UI map must be known and must not have flag `0x80`. Its system selects the candidates. Return the override ID and the winner's position converted to that map, if at least one row of the override has the world map or a negative `MapID`.
- [x] **INFERRED:** the conversion uses the rectangles of `GetMapRectOnMap`, so the override must be the winner or one of its parents.
- [x] **INFERRED:** without a candidate, or when the override fails, return zero values.

## Data scope

- **VERIFIED:** the Retail `UiMapAssignment` export is build 12.1.5.70783. Its applicability to the selected 12.1.5.70575 pin is **INFERRED**; exact parity is not verified.
- **VERIFIED (12.1.5.70783):** negative-`MapID` assignment rows reference AreaIDs 0 and 14620. The complete AreaTable export has 10,046 rows and zero unreadable records. AreaID 14620 is present with exported `ContinentID` 2444; ID 0 is absent. The committed reduced CSV keeps only the referenced ID/field pair that exists.
- **VERIFIED (12.1.5.70783 catalog):** UI maps 1408 and 2311 are Zones with negative-`MapID` assignment rows that reference AreaID 0. Zones 997, 1158, 1523, and 2107 have no assignment rows. The first pair is not equivalent to the second: their assignment rows fail the AreaTable lookup in the committed export.
- **INFERRED:** CSV row order is the simulator's tie-visitation choice; native iterator order is unknown.
- PTR, Forever, Mists and Era read their own rows. Anniversary reads the Era rows. Wrath reads the Retail rows for its listed maps; the zone regions are **INFERRED** equal.

## How it works

- The [Retail API investigation](../wiki/investigations/patch-8-0-1-api-audit.md#retail-map-world-position) records native evidence and its limits.
- The [layout system](../layout-system.md) describes simulator coordinates and frame geometry.

## Implementation inventory

- `src/c_api/c_map/world_position.rs`: both functions, their arguments and the two projections.
- `src/c_api/c_map/assignment_choice.rs`: the choice between the rows of a world map.
- `src/c_api/c_map/assignments.rs`: the assignment rows and map systems of the client.
- `src/bin/wow_cli/gen_ui_maps.rs`: repository-CSV assignment generator, including `AreaID`.
- `src/bin/wow_cli/gen_area_table.rs`: reduced Retail AreaTable generator.
- `crates/sim-data-profile/data/ui_map_assignments_retail.rs`: generated assignment rows.
- `crates/sim-data-profile/data/area_table_retail.rs`: generated AreaTable ID/u16 lookup.

## Tests asserting this spec

- `tests/c_map_api.rs`: Mulgore point, off-center transform, overlap selection, outside extrapolation, signed-ID truncation, Usage errors, negative-MapID resolution, unresolved AreaID 0, and catalog-derived no-world Zones.
- `tests/patch_8_0_1_map_coordinates.rs`: on all clients, a zone hit, both extrapolations, the round trip, the override map and calls without a result.
- `src/c_api/c_map/world_position_tests.rs`: the projection, a region without a span and the world map of a negative row.
- `src/c_api/c_map/assignment_choice_tests.rs`: the choice, with and without a region that contains the position.

## Known gaps (current cycle)

- **INFERRED:** exact row parity between builds 12.1.5.70783 and 12.1.5.70575 is not verified.
- Native iterator row order is unknown. CSV order is only an **INFERRED** tie choice.
- **INFERRED from R88x and the committed build data:** negative assignments with AreaID 0 cannot resolve from this AreaTable export. Native runtime data for build 12.1.5.70688 was not measured against the 70783 export.
- An override that is neither the winner nor one of its parents returns nothing. Natively a cached relation between the two maps decides (**VERIFIED**); the content of that cache is **UNKNOWN**, and the simulator has no data for it.
- On Wrath the override works only for the winner itself, because Wrath has no rectangles between maps.
- Rows of related world maps are not candidates, and player conditions of Retail rows are not checked.
- **UNKNOWN:** the native result for NaN and infinite coordinates. The simulator calculates with them.

## Out of scope

- A `UiMapAssignment` export for Wrath; build 3.4.3.53788 has one.
