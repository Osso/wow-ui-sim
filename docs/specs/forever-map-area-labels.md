# Forever explored-area labels

The Forever World Map shows the first named explored area under the pointer when it does not resolve a more specific child map. The area ID is distinct from the UI map ID.

## What it must do

- [x] The original area-label `OnUpdate` displays Alexston Farmstead and The Dust Plains at their two Westfall overlay positions.
- [ ] `C_Map.GetAreaInfo` gives the name of each ID in the `AreaTable` of Forever (`data/blizzard/areas/wowforever.tsv`), and nil for an absent ID.

## Evidence and applicability

- **VERIFIED (Forever 70707 source):** `Blizzard_WorldMap_Mainline.toc:3,20–22` selects the original World Map, with the Shared Map Data Providers dependency. `Blizzard_WorldMap.lua:245` attaches the provider. `Blizzard_SharedMapDataProviders_Mainline.toc:23` selects `AreaLabelDataProvider.xml:3–5,24–27`, which binds the label update. `AreaLabelDataProvider.lua:72–94,140–148,200–230` reads the name and paints the original FontString. `Blizzard_FrameXMLUtil.toc:5,14` selects `Mainline/MapUtil.lua:62–73`; `MapDocumentation.lua:34–45` declares `C_Map.GetAreaInfo`.
- **VERIFIED (simulator Forever map exploration):** The existing Westfall exploration model returns IDs 219 and 922 at the tested positions. The names come from the `AreaTable` of Forever: 219 is Alexston Farmstead and 922 is The Dust Plains.

## How it works

- [System model](../wiki/systems/forever-map-area-labels.md)
- [Map art data](map-art-data.md)

## Implementation inventory

- `src/c_api/c_map.rs`: area name reads.
- `crates/sim-quests/src/c_api/c_map_exploration_info.rs`: existing Rust explored-area hit lookup.

## Tests asserting this spec

- `tests/forever_shipped_scenario.rs::original_map_area_label_displays_two_explored_areas`: two Westfall labels on the original XML template. The test supplies mouse focus and normalized coordinates without changing the label or lookup code.

## Known gaps (current cycle)

- [ ] The native return count for a missing ID is unverified.

## Out of scope

Map waypoint pins, map art, exploration progression, and other profiles' area catalogs.
