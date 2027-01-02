# Wrath world map: explored areas and floors

## What it must do

- [ ] `GetNumMapOverlays` and `GetMapOverlayInfo` give the explored areas of the shown map; the stock map draws each over the base map (VERIFIED: `WorldMapFrame.lua:304-359`). Every area is explored, as on the later clients. INFERRED: the pictures and places of Classic 3.4.3 are those of 3.3.5, and the map point is 0, 0.
- [ ] The world map, the cosmic map, continents, towns, Wintergrasp and Hrothgar's Landing have no area with a picture, so the count is 0 and stale areas are hidden.
- [ ] The Alterac Mountains are a zone of the Eastern Kingdoms.
- [ ] `GetNumDungeonMapLevels` is 2 for Dalaran (VERIFIED: two `DUNGEON_FLOOR_DALARAN` names in `GlobalStrings.lua`) and 0 for the other maps; then the floor selector is hidden.
- [ ] `GetCurrentMapDungeonLevel` is 0 on a map without floors. A new map starts at floor 1. `SetDungeonMapLevel` shows a floor of the map and fires `WORLD_MAP_UPDATE`; INFERRED: another number does nothing.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/wrath_globals/world_trade/world_map/overlays.rs`, `floors.rs`, `zones.rs`
- `data/blizzard/wrath_map_overlays.tsv` from `tools/gen_wrath_map_overlays.py`

## Tests asserting this spec

- `tests/wrath_world_map_areas.rs`, `tests/wrath_unmasked_residuals.rs`, `tests/wrath_startup_boolean_consumers.rs`

## Known gaps (current cycle)

- [ ] Maps of dungeons and raids are not modeled, so their floors are not either.
- [ ] The Alterac Mountains have no rectangle in the Retail data: no click on the continent map opens them and the player is not shown on them.
