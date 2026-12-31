# Graveyards on the world map

Every client but Wrath has the query. VERIFIED: Retail and Forever `DeathInfoDocumentation.lua:41–53,193–203` declare a map ID and a table of graveyard records. R88h173 verifies that both native publishers return one table even for zero rows, emit the prepared rows in sequence, and take eligibility from the prepared records. The selected World Map provider acquires a graveyard pin for each returned record.

## What it must do

- [ ] INFERRED (from R88h173): `A_Admin.SetMapGraveyards({mapID, graveyards})` replaces the selected map's observations and announces `REQUEST_CEMETERY_LIST_RESPONSE(false)` (the host is not a gossip interaction). VERIFIED: both `DeathInfoDocumentation.lua:153–157` blocks declare a required `isGossipTriggered` Boolean. Each row supplies `graveyardID`, `areaPoiID`, `x`, `y`, `name`, `textureIndex` and `isGraveyardSelectable`.
- [ ] INFERRED: `C_DeathInfo.GetGraveyardsForMap(uiMapID)` returns these rows in supply order with a `Vector2D` position from `x` and `y`. An unsupplied map returns an empty table; an empty replacement clears only that map.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/c_api/c_death_info/graveyards.rs`: list input and map-specific `GraveyardMapInfo` projections.

## Tests asserting this spec

- `tests/world_map_interaction_close.rs`: original graveyard pins for two maps, both selection states, and removal on a list response.
- `tests/classic_map_data.rs`: supplied rows on Mists, Era and Anniversary, whose world map adds no graveyard pins.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native cemetery data source, lifecycle, ordering and eligibility rules.

## Out of scope

Graveyard selection or resurrection rules and transport to cemeteries.
