# Hybrid minimap display and POI coordinates

Retail 12.1.5.70783 and Forever 1.60.1.70707 publish `C_Minimap.SetDrawGroundTextures`, `C_Minimap.SetIgnoreRotateMinimap`, `C_Minimap.GetPOITextureCoords`, and `C_Map.GetMapWorldSize`. The original Hybrid Minimap uses the display controls and world dimensions. The World Map's original POI template uses the sprite coordinates.

## What it must do

- [ ] `SetDrawGroundTextures(draw)` accepts a Boolean and changes the draw request without changing the independent force-draw flag. `GetDrawGroundTextures()` reports their logical OR. The supported scenarios start with the request on and the force flag off. The original hybrid widget requests off when shown and on when hidden.
- [ ] `SetIgnoreRotateMinimap(ignore)` accepts a Boolean, writes the flag reported by `IsRotateMinimapIgnored()`, and does not change `rotateMinimap`. The original hybrid widget writes true on show and false on hide.
- [ ] `GetPOITextureCoords(index?)` returns left, right, top and bottom. Omission or nil chooses index zero. Convert a signed 32-bit number by truncation toward zero. Indices outside `0..391` return four zeros. The simulator uses the native initializer’s zero-start geometry. The icon grid is 14 × 28 cells with an 18-pixel stride; its edges are `[origin + 1, origin + 18]` in the 256 × 512 `Interface/Minimap/POIIcons` asset. Mists, Era and Anniversary publish it also: their `SharedMapPoiTemplates.lua:48` calls it for the pin of a gossip place. INFERRED: the same arithmetic there. Test: `the_world_map_shows_the_corpse_and_the_place_a_guard_marked`.
- [ ] `GetMapWorldSize(uiMapID)` reads the pinned `UiMapAssignment` rows. In source order, compute width from the clamped world Y span divided by the second UI span, and height from the clamped world X span divided by the first UI span. Select the first strictly positive pair; otherwise return the last computed pair, or `(0, 0)` if no assignment exists. Do not use map art pixel dimensions.

- [ ] Retail and Forever `C_Minimap.GetUiMapID()` returns the optional minimap map ID supplied by `A_Admin.SetMinimapPresentationState` (`uiMapId`), independent of world-map selection. Without a supplied map, or with a supplied ID of zero, it returns nil. **INFERRED:** the original Hybrid Minimap uses that absence to hide and switches its canvas on a new ID (`Blizzard_HybridMinimap.lua:71–79`). The native selection policy is UNKNOWN.

## Evidence and applicability

- **VERIFIED declarations:** `MinimapDocumentation.lua:70,202,212` and `MapDocumentation.lua:420` in both pinned generated documentation add-ons.
- **VERIFIED consumers:** `Blizzard_HybridMinimap.toc:6` selects `Blizzard_HybridMinimap.xml`, which loads `Blizzard_HybridMinimap.lua:44–53,99–105`. `Blizzard_SharedMapDataProviders_Mainline.toc:11` selects `SharedMapPoiTemplates.xml`, which includes `SharedMapPoiTemplates.lua:45–57` (path relative to the add-on).
- **VERIFIED native scope (R88h139):** the display flags, sprite arithmetic and dimension iteration were observed in Retail 12.1.5.70688 and Forever 1.60.1.70707. **INFERRED:** equivalent Retail 70783 machine behavior, DB2 field mapping and source order as native iterator order.

## How it works

- [Map inputs](world-map-api-inputs.md)
- [Minimap view radius](minimap-filter-default.md#supplied-view-radius-inferred)

## Implementation inventory

- `crates/sim-quests/src/c_api/c_minimap_tracking/poi_texture_coords.rs`: indexed crop coordinates.
- `src/c_api/scenario_observations/{activity_readings,minimap_presentation}.rs`: draw and rotation flags; existing admin seams.
- `src/c_api/c_map/{world_size,assignments}.rs`: dimensions from pinned assignment rectangles.

## Tests asserting this spec

- `tests/api_gaps_45_consumers.rs`: original hybrid widget show/hide and zoom; original World Map gossip pin texture coordinates on two maps.

## Known gaps

- [ ] The origin of the native startup seed and whether it is always zero, native coercion for nonnumeric indices, the subsystem that writes the independent force-draw flag and its lifecycle, and native assignment traversal for tied rows are not established.

## Out of scope

- Do not synthesize native world art, add CVar writes, or change profiles outside Retail and Forever, except for `GetPOITextureCoords`.
