# Map art data

`C_Map.GetMapArtID`, `GetMapArtLayers`, and `GetMapArtLayerTextures` use the shared generated `UiMapXMapArt` relation. Era, Anniversary and WoW Forever (`cfg(client_map_tables)`) read client table exports instead (Anniversary the Era files): map list, art, explored overlays and map rectangles. Their simulator implementation lives in `src/c_api/c_map.rs`; see the [texture and atlas system](../texture-atlas-system.md) for rendering details.

## What it must do

- [x] Return the art ID from the generated map-art record for a known map with art data.
- [x] Return layer dimensions and tile IDs from the same generated map-art record.
- [x] Return `0` for a known map without generated art data, and no values for an unknown map.
- [ ] Era and Anniversary: 54 maps from build 1.15.9.70576; no art, and `MapHasArt` false, for a map that is not in the export.
- [ ] Era, Anniversary and Forever: `C_Map.GetMapInfo` returns nothing for 0 and for an ID that is not in the export (INFERRED).
- [ ] `GetMapRectOnMap` starts with the whole map and places it in each parent up to the top map, without a cut at the edges. It returns `0, 0, 0, 0` when the top map is not an ancestor or a map between has no rectangle, and nothing for an unknown map ID. VERIFIED: calculation for Forever, Mists and Retail (clean-room answer 135). INFERRED: return values, and all of it for the other clients.
- [ ] Era, Anniversary and Forever: the rectangle of a map in its parent is the first pair of a child and a parent row of `UiMapAssignment` with the same `MapID`. UNKNOWN: the native row order; the simulator uses the file order.
- [ ] `GetMapInfoAtPosition` returns the child whose rectangle contains the point (edges included) and whose center is nearest; the first child wins a tie. Map types 4, 5 and 6 are excluded. Without a child it returns nothing.
- [ ] `MapHasArt` is `false` for an unknown map (Retail, Forever, Era, Anniversary).
- [ ] Era and Anniversary: the player starts on map 1429 at (0.42, 0.65), in Elwynn Forest, Goldshire. The position is INFERRED from the example quests.
- [x] Keep the ID, layer dimensions, and tile count consistent for maps 947 and 2248 on Retail and WoW Forever.

## How it works

- [Texture and atlas system](../texture-atlas-system.md)
- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/c_api/c_map.rs` — map-art API lookups.
- `src/client_map_tables.rs` — table exports of Era (also Anniversary) and Forever; `src/map_art.rs` and `src/map_exploration.rs` read them.
- `src/c_api/c_map/map_rects.rs` — the rules of map rectangles and child choice, for all clients.
- `src/c_api/c_map/assignments.rs` — world regions, rectangle in the parent, and player position of Era, Anniversary and Forever.
- `src/c_api/c_map/seeded_rects.rs` — supplied rectangles of the other clients.
- `src/lua_api/state/defaults/maps_client.rs` — map list of Era, Anniversary and Forever.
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
- `tests/map_regions.rs`

## Known gaps (current cycle)

- Forever still falls back to the shared catalog for the art of a map that is not in its export.
- `UiMapLink` can replace a rectangle. Forever 1.60.1.70707 has no rows in it. The Era table is not available, so its links are not modeled.
- Natively, zone position data decides before a calculated rectangle does; the simulator does not have it. A point near the edge of a zone can therefore give the neighbor zone.
- The flag that lets Retail and Forever select a map of type 4, 5 or 6 is not known. On Forever no such map has a rectangle.
- Mists and Wrath: `MapHasArt` is true for each positive ID, and `GetMapInfo` gives generic details for an unknown positive ID.
- Mists and Wrath use the shared map list and art.

## Out of scope

- Native map-art parity outside the supplied map IDs.
