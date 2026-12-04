# Next super-tracked waypoint on the world map

VERIFIED: Retail and Forever `InGameNavigationDocumentation.lua:39–53` declare a map ID input and three results on success. R88h173 verifies that both native success paths publish both numbers followed by a counted string, including an empty string. The selected World Map provider displays a waypoint pin at those coordinates and retains the accompanying text.

## What it must do

- [ ] INFERRED (from R88h173): `A_Admin.SetMapNavigationWaypoint(uiMapID, x, y, description)` supplies one normalized map projection. The query returns the selected map's coordinates and description, without borrowing data from other maps.
- [ ] INFERRED: `A_Admin.SetMapNavigationWaypoint(uiMapID, nil)` removes that projection without changing other maps. A missing projection returns no values (VERIFIED on the Forever failure branch, R88ff).
- [ ] INFERRED: The host supplies and clears the route projections and publishes `SUPER_TRACKING_PATH_UPDATED` on changes, which marks the original provider dirty.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/c_api/c_navigation/map_waypoint.rs`: map-indexed waypoint host input and `C_Navigation.GetNextWaypointForMap`.

## Tests asserting this spec

- `tests/world_map_interaction_close.rs`: original waypoint pin observations on two world-map pages and after clearing one projection.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native route choice, lifetime, map transformations, priority, and Retail native miss arity.

## Out of scope

Route generation and non-map navigation arrows.
