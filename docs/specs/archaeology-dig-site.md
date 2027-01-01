# Archaeology dig site

`CanScanResearchSite()` tells if the player stands on a dig site. Reported missing in issue #89: `ArchaeologyProgressBar.lua:22` failed in `OnUpdate`.

## What it must do

Evidence: clean-room request 84 (Retail 12.1.5, Forever 1.60.1), `Blizzard_FrameXML/ArchaeologyProgressBar.lua`, and the [Warcraft Wiki page](https://warcraft.wiki.gg/wiki/API:CanScanResearchSite).

- [ ] VERIFIED on Retail and Forever: the result is a Lua boolean. It is true while the player stands on a dig site, and false otherwise. The start state is false.
- [ ] The vendor progress bar closes after the player leaves the dig site, and stays open on it.
- [ ] When a find is complete, the stock alert asks `GetArchaeologyRaceInfoByID(branchID)` for the race. VERIFIED on Retail and Forever (answer 543), INFERRED on Mists: it gives the same six values as `GetArchaeologyRaceInfo(index)`; an unknown race gives `"UNKNOWN", nil, 0, 0, 0, 0`; an argument that is no number gives the usage error.
- [ ] `A_Admin.SetOnDigSite(onDigSite)` changes the state. It sends no event.
- [ ] INFERRED from the client list of the wiki: Retail, PTR, Forever and Mists have the function; Wrath, Era and Anniversary do not.

## Implementation inventory

- `crates/sim-base/src/lua_api/sim_substates/archaeology.rs`: `on_dig_site`.
- `crates/sim-items/src/lua_api/globals/archaeology.rs`: the function and the admin setter.

## Tests asserting this spec

- `tests/archaeology_dig_site.rs`, `tests/archaeology_race_summary.rs`

## Known gaps

- [ ] The Forever client compares the player position with the site list of the map and the area of each site (INFERRED). The simulator has no dig site areas, so the zone and the player position do not change the state.
