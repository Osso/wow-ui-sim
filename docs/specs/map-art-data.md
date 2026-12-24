# Map art data

`C_Map.GetMapArtID`, `GetMapArtLayers`, and `GetMapArtLayerTextures` use the shared generated `UiMapXMapArt` relation. Era, Anniversary and WoW Forever (`cfg(client_map_tables)`) read client table exports instead (Anniversary the Era files): map list, art, explored overlays and map rectangles. Mists (`cfg(client_ui_map_table)`) reads only its own map list. Their simulator implementation lives in `src/c_api/c_map.rs`; see the [texture and atlas system](../texture-atlas-system.md) for rendering details.

## What it must do

- [x] Return the art ID from the generated map-art record for a known map with art data.
- [x] Return layer dimensions and tile IDs from the same generated map-art record.
- [x] Return `0` for a known map without generated art data, and no values for an unknown map.
- [ ] Era and Anniversary: 54 maps from build 1.15.9.70576; no art, and `MapHasArt` false, for a map that is not in the export.
- [ ] Mists: 536 maps from build 5.5.4.70268, with the shared art.
- [ ] `C_Map.GetMapInfo` returns nothing for 0 and for an ID without a map record (INFERRED).
- [ ] `GetMapRectOnMap` starts with the whole map and places it in each parent up to the top map, without a cut at the edges. It returns `0, 0, 0, 0` when the top map is not an ancestor or a map between has no rectangle, and nothing for an unknown map ID. VERIFIED: calculation for Forever, Mists and Retail (clean-room answer 135). INFERRED: return values, and all of it for the other clients.
- [ ] Era, Anniversary and Forever: the rectangle of a map in its parent is the first pair of a child and a parent row of `UiMapAssignment` with the same `MapID`. UNKNOWN: the native row order; the simulator uses the file order.
- [ ] Era, Anniversary and Forever: `GetMapInfoAtPosition` reads the zone position grid of the world map. It converts the UI position to a world position, takes the area of the grid cell, then the map assigned to that area or its nearest parent area, and goes up to the map below the queried map. The result can be the queried map or a map beside it. An empty cell gives nothing. VERIFIED for Forever by static analysis (clean-room answer 138); INFERRED for Era and Anniversary.
- [ ] The map of an area is the best row of `UiMapAssignment`. First difference decides: world region contains the position (edges included); smaller `OrderIndex`, only between rows of the same map; nearer parent area, a row without an area last; row that names the world map; smaller world width for each UI width; nearer region center; first row in the table. If the best row does not contain the position, the function returns nothing. So a coast outside the region of its zone gives the continent. VERIFIED for Forever, Mists and Retail (clean-room answer 142), INFERRED for Era and Anniversary.
- [ ] `ignoreZoneMapPositionData` (argument 4) gives nothing where the world map has a grid.
- [ ] Without a grid, `GetMapInfoAtPosition` returns the child whose rectangle contains the point (edges included) and whose center is nearest; the first child wins a tie. Map types 4, 5 and 6 are excluded. Without a child it returns nothing.
- [ ] `MapHasArt` is one `false` for an unknown map and for a map without art (INFERRED for the unknown map).
- [ ] Era and Anniversary: the player starts on map 1429 at (0.42, 0.65), in Elwynn Forest, Goldshire. The position is INFERRED from the example quests. Mists: the same place on its map 37.
- [x] Keep the ID, layer dimensions, and tile count consistent for maps 947 and 2248 on Retail and WoW Forever.

## How it works

- [Texture and atlas system](../texture-atlas-system.md)
- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/c_api/c_map.rs` — map-art API lookups.
- `src/client_map_tables.rs` — table exports of Era (also Anniversary) and Forever, and the Mists map list; `src/map_art.rs` and `src/map_exploration.rs` read them.
- `src/c_api/c_map/map_rects.rs` — the rules of map rectangles and child choice, for all clients.
- `src/c_api/c_map/zone_grid.rs` — zone position grid of Era, Anniversary and Forever: UI to world, world to cell, area to map.
- `tools/gen_zone_position_grid.py` — generates `ZonePositionRuns.csv` and `ZonePositionAreas.csv` in `data/db2/<build>/`.
- `src/c_api/c_map/assignments.rs` — world regions, rectangle in the parent, and player position of Era, Anniversary and Forever.
- `src/c_api/c_map/seeded_rects.rs` — supplied rectangles of the other clients.
- `src/lua_api/state/defaults/maps_client.rs` — map list of Era, Anniversary, Forever and Mists.
- `src/lua_api/state/defaults/maps.rs` — seeded map identity and hierarchy; art IDs are not stored here.
- `src/lua_api/state_types/collections.rs` — `MapData` fields other than generated art data.
- `crates/sim-data/src/lib.rs` — shared generated map-art module.
- `crates/sim-data/data/map_art.rs` — generated map-to-art, layer, and tile records.
- `tests/c_map_probes.rs` — API consistency tests.
- `tests/blizzard_map_canvas_loads.rs` — two-map world-map loading proof.

## Tests asserting this spec

- `tests/c_map_probes.rs::get_map_art_apis_share_generated_relation`
- `tests/blizzard_map_canvas_loads.rs::world_map_canvas_uses_model_for_two_maps`
- `tests/era_world_map.rs`
- `tests/mists_start_map.rs`
- `tests/c_map_api.rs::test_unknown_map_ids_have_no_info_and_no_art`
- `tests/map_regions.rs`

## Known gaps (current cycle)

- Forever still falls back to the shared catalog for the art of a map that is not in its export.
- `UiMapLink` can replace a rectangle. Forever 1.60.1.70707 has no rows in it. The Era table is not available, so its links are not modeled.
- Only the world maps 0 and 1 name a grid; the battlegrounds and the Forever maps 2991 and 2997 have none. One cell is 267 yards, so a point near a zone edge can still give the neighbor: about half of the Forest's Edge rectangle in Elwynn Forest gives Westfall (calculated from the grid).
- Mists and Retail have no zone position data here: the repository has no `Map` export (`ZmpFileDataID`) and no grid for them. They use rectangles. There, a point in Jerod's Landing or at Ridgepoint Tower can give Duskwood, and a point in Forest's Edge can give Westfall, when the supplied rectangles overlap (INFERRED from the Era regions).
- The flag that lets Retail and Forever select a map of type 4, 5 or 6 is not known. On Forever no such map has a rectangle.
- Mists uses the shared art and overlays; its maps 1463, 1464, 2104, 2340 and 2473 have no art there. It has no `UiMapAssignment` rows here: the player has the same position on every map, and `GetMapInfoAtPosition` gives a map only for supplied rectangles.
- Wrath uses the seeded map list with Retail IDs, and the shared art. The Wrath export 3.4.3.53788 has other IDs (Elwynn Forest is 1429).

## Out of scope

- Native map-art parity outside the supplied map IDs.
