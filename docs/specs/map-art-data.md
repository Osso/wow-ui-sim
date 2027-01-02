# Map art data

`C_Map.GetMapArtID`, `GetMapArtLayers`, and `GetMapArtLayerTextures` use the shared generated `UiMapXMapArt` relation. Era, Anniversary and WoW Forever (`cfg(client_map_tables)`) read client table exports instead (Anniversary the Era files): map list, art, explored overlays and map rectangles. Mists (`cfg(client_ui_map_table)`) reads its own map list, map rectangles and zone position grids. Retail and PTR read their `UiMapAssignment` rows and the Retail grids. Their simulator implementation lives in `src/c_api/c_map.rs`; see the [texture and atlas system](../texture-atlas-system.md) for rendering details.

## What it must do

- [x] Return the art ID from the generated map-art record for a known map with art data.
- [x] Return layer dimensions and tile IDs from the same generated map-art record.
- [x] Return `0` for a known map without generated art data, and no values for an unknown map. A map is known if `SimState.maps` or the generated `UiMap` table has it, as for `MapHasArt`.
- [ ] Era and Anniversary: 54 maps from build 1.15.9.70003; no art, and `MapHasArt` false, for a map that is not in the export.
- [ ] Mists: 536 maps from build 5.5.4.70268, with the shared art.
- [ ] A `C_Map.GetMapInfo` argument that is nil gives the usage; numeric text is accepted and a fraction is cut off (VERIFIED for the integer reader, answer 492); another value outside the 32-bit range gives the range and the usage. The error names the function as the call does, `?` for a direct `pcall` (VERIFIED, answer 409; the texts are INFERRED from Wowless).
- [ ] `C_Map.GetMapInfo` returns nothing for 0 and for an ID without a map record (INFERRED).
- [ ] `GetMapRectOnMap` starts with the whole map and places it in each parent up to the top map, without a cut at the edges. It returns `0, 0, 0, 0` when the top map is not an ancestor or a map between has no rectangle, and nothing for an unknown map ID. VERIFIED: calculation for Forever, Mists and Retail (clean-room answer 135). INFERRED: return values, and all of it for the other clients.
- [ ] All clients except Wrath: the rectangle of a map in its parent is the first pair of a child and a parent row of `UiMapAssignment` with the same `MapID`. UNKNOWN: the native row order; the simulator uses the file order.
- [ ] All clients except Wrath: `GetMapInfoAtPosition` reads the zone position grid of the world map. It converts the UI position to a world position, takes the area of the grid cell, then the map assigned to that area or its nearest parent area, and goes up to the map below the queried map. The result can be the queried map or a map beside it. An empty cell gives nothing. VERIFIED for Forever, Mists and Retail by static analysis (clean-room answer 138); INFERRED for Era, Anniversary and PTR.
- [ ] PTR reads the Retail grid tables: the exports 12.1.7.70493 and 12.1.5.70783 give the same rows.
- [ ] Retail and PTR: name, type and parent of every map come from the generated `UiMap` table. `SimState.maps` lists only the IDs that take map groups, levels and unit positions.
- [ ] The map of an area comes from the `UiMapAssignment` rows of the area, then of its parent areas, then of its world map (the [generic rows or the representative](map-world-position.md#world-to-map)). Rows of UI map types 0 and 1, of another map system than the queried map, and of systems above 3 do not count. Each row is compared with the current winner; the first difference decides, and the first row wins a tie. VERIFIED for Forever, Mists and Retail (clean-room answers 142 and 151); INFERRED for the other clients:
  1. A row whose world region contains the position wins. If no region contains it, there is no result here; `GetMapPosFromWorldPos` keeps the outside winner ([contract](map-world-position.md)).
  2. Smaller `OrderIndex`, only between two rows of the same UI map.
  3. Nearer area; a row without an area is last.
  4. A row with a world map goes before a row without one.
  5. Smaller scale: world X width divided by UI X width.
  6. Smaller distance to the center of the world region.
- [ ] Not modeled in this choice: WMO keys, height, related world maps and player conditions. The zone position lookup itself supplies no WMO key and no height.
- [ ] Gap: Retail and PTR rows are grouped by UI map and have no `OrderIndex`. In the 12.1.5.70783 and 12.1.7.70493 exports neither changes the map of any grid cell center. UNKNOWN: the native row order; the simulator uses the file order.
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
- `crates/sim-base/src/client_map_tables.rs` — table exports of Era (also Anniversary) and Forever, the Mists map list and rectangles, and the grids of these clients and Retail; `crates/sim-base/src/map_art.rs` and `crates/sim-base/src/map_exploration.rs` read them.
- `crates/sim-quests/src/c_api/c_map/map_rects.rs` — the rules of map rectangles and child choice, for all clients.
- `crates/sim-quests/src/c_api/c_map/zone_grid.rs` — zone position grid of all clients except Wrath: UI to world, world to cell, area to map.
- `src/c_api/c_map/assignment_choice.rs` — the choice between the assignment rows of an area.
- `tools/gen_zone_position_grid.py` — generates `ZonePositionRuns.csv` and `ZonePositionAreas.csv` in `data/blizzard/db2/<build>/`, and `UiMapSystem.csv` for Retail.
- `src/c_api/c_map/assignments.rs` — world regions of the maps.
- `src/c_api/c_map/assignment_rects.rs` — rectangle in the parent, for all clients except Wrath.
- `src/c_api/c_map/player_position.rs` — player position of Era, Anniversary and Forever.
- `crates/sim-quests/src/c_api/c_map/seeded_rects.rs` — supplied rectangles of Wrath.
- `crates/sim-base/src/lua_api/state/defaults/maps_client.rs` — map list of Era, Anniversary, Forever and Mists.
- `crates/sim-base/src/lua_api/state/defaults/maps.rs` — map ID list of Retail, PTR and Wrath; art IDs are not stored here.
- `src/lua_api/state_types/collections.rs` — `MapData` fields other than generated art data.
- `crates/sim-data/src/lib.rs` — shared generated map-art module.
- `crates/sim-data/data/blizzard/map_art.rs` — generated map-to-art, layer, and tile records.
- `tests/c_map_probes.rs` — API consistency tests.
- `tests/blizzard_map_canvas_loads.rs` — two-map world-map loading proof.

## Tests asserting this spec

- `tests/c_map_probes.rs::get_map_art_apis_share_generated_relation`
- `tests/blizzard_map_canvas_loads.rs::world_map_canvas_uses_model_for_two_maps`
- `tests/era_world_map.rs`
- `tests/mists_start_map.rs`
- `tests/c_map_api.rs::test_unknown_map_ids_have_no_info_and_no_art`
- `tests/map_regions.rs`
- `tests/zone_position_maps.rs`

## Known gaps (current cycle)

- Forever still falls back to the shared catalog for the art of a map that is not in its export.
- `UiMapLink` can replace a rectangle. Forever 1.60.1.70707 has no rows in it. The Era table is not available, so its links are not modeled.
- Era and Forever: only the world maps 0 and 1 name a grid; the battlegrounds and the Forever maps 2991 and 2997 have none. One cell is 267 yards, so a point near a zone edge can still give the neighbor: about half of the Forest's Edge rectangle in Elwynn Forest gives Westfall (calculated from the grid).
- Mists has grids for the world maps 0, 1, 530 and 571; Pandaria (870) has none. Retail has grids for 24 world maps; the Shadowlands (2222) have none. Elsewhere the rectangles decide.
- `UiMapAssignment` rows of Retail with a negative `MapID` (5) have no grid here; natively the world map then comes from the area.
- `UiMap` flag bit 18 lets Retail and Forever query a map of type 4, 5 or 6. It is not modeled; one Retail map of these types has it.
- Mists uses the shared art and overlays; its maps 1463, 1464, 2104, 2340 and 2473 have no art there. The player has the same position on every map of Mists, Retail and PTR.
- Wrath uses the map ID list with the Retail `UiMap` rows, and the shared art. The Wrath export 3.4.3.53788 has other IDs (Elwynn Forest is 1429).

## Out of scope

- Native map-art parity outside the supplied map IDs.
