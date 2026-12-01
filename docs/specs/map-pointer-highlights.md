# World-map pointer highlights

`C_Map.GetMapHighlightInfoAtPosition` returns highlight artwork for a point on a UI map. Retail 70783 and Forever 70707 `MapDocumentation.lua:264–285` declare three numeric inputs, eight result slots on a hit, and permit zero results.

## What it must do

- [x] The original Retail world-map pin shows different artwork at two hit positions and hides it at a non-matching position or when the pointer leaves the pin. Its geometry query does not require mouse input eligibility.
- [x] INFERRED: use normalized hit rectangles supplied separately from artwork placement. An unsupplied map or unmatched point returns zero results. Compare squared distances to the centers of matching rectangles.
- [ ] INFERRED: equal distances retain the first supplied match.
- [ ] An atlas, a file ID, or both can identify the artwork. The original Lua prefers an atlas. Crop percentages, dimensions and offsets are supplied; they are not derived from the hit region.
- [ ] `A_Admin.SetMapHighlights(uiMapID, regions)` replaces one known map's regions, or clears them with `{}`. A row supplies `left`, `right`, `top`, `bottom`, `fileDataID` and/or `atlasID`, `texturePercentageX`, `texturePercentageY`, `textureX`, `textureY`, `scrollChildX`, and `scrollChildY`.

## How it works

- [Retail map and service observations](../wiki/investigations/retail-map-and-service-observations.md#world-map-highlight)

## Implementation inventory

- `src/c_api/c_map/highlights.rs` — map-specific region input, hit test and result tuple.

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs` — original XML highlight pin through pointer movement and OnUpdate.

## Known gaps (current cycle)

- [ ] VERIFIED (Retail 70688, R88h140): the display lookup uses UiMapArt and UiMapLink overrides after the native position selector has chosen its result. Native hit-mask handling, inter-child priority and exact miss arity remain UNKNOWN. No production highlight catalog is inferred from the art bounds.

## Out of scope

Pulse artwork, Blizzard map geometry changes, and native catalog generation.
