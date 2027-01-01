# Timed area POI classification

`C_AreaPoiInfo.IsAreaPOITimed` classifies static area POI data. Retail and PTR pinned `Blizzard_APIDocumentationGenerated/AreaPoiInfoDocumentation.lua:124-137` declare the API and its two results. See [data and evidence](../wiki/systems/area-poi-timed.md).

## What it must do

- [ ] Retail and PTR accept a required numeric ID, including numeric strings, truncate fractions toward zero, and reject invalid and out-of-range arguments.
- [ ] Return exactly two values: false and nil when no qualifying record exists; otherwise true and the POI's hide-timer flag.
- [ ] Classify from the pinned AreaPOI and PlayerCondition export, independent of timer cache and clock state.

## How it works

- [Area POI timed data](../wiki/systems/area-poi-timed.md).

## Implementation inventory

- `src/c_api/c_area_poi_info.rs`: API registration and classification.
- `crates/sim-quests/src/c_api/area_poi_timed_data.rs`, `area_poi_timed_data_mists.rs`, `area_poi_timed_data_era.rs`: generated classification data of Retail and PTR, Mists, and Era and Anniversary.
- `tools/gen_area_poi_timed.py`: reproducible CSV selection.

## Tests asserting this spec

- `tests/blizzard_frame_xml_util_loads.rs`: original consumer and argument and classification cases.
- `tests/patch_8_1_5_publication_fixes.rs`: a timed and a not timed point of the Classic clients.

## Known gaps (current cycle)

- [ ] GREEN verification is pending.
- [ ] Equality between 70391 export records and client 70688 records is unknown.

## Out of scope

Live server timer cache, expression evaluation, and server state are separate from static classification.

## Forever timer metadata

VERIFIED: Forever `AreaPoiInfoDocumentation.lua:124–138` declares the same two results. `Blizzard_FrameXMLUtil.toc` selects `AreaPoiUtil.lua` (mainline family), which reads both at line 5. INFERRED: `A_Admin.SetAreaPoiTimerMetadata(id, hideTimerInTooltip)` supplies the static metadata; nil removes it. No Retail catalog data is assumed for Forever.

- [x] Original tooltip shows for visible timer metadata and not for hidden or absent metadata (`tests/forever_visible_ui_16_shared.rs`).

## Classic clients

VERIFIED: `AreaPoiInfoDocumentation.lua:57` of Mists, Era and Anniversary declares one result, `isTimed`, and says that the function "statically determines if the POI is timed". `AreaPOIDataProvider.lua:63` reads it before `GetAreaPOITimeLeft`. Wrath stock Lua has no use, so the function stays absent there.

- [ ] The function gives one value: true for a point whose condition has a world state expression in the tables of the client (Mists 5.5.4.70268, Era 1.15.9.70003), otherwise false. INFERRED: the selection rule is the one of Retail. Anniversary reads the Era tables.
