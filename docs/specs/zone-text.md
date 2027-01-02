# Zone and subzone text

The zone texts of the player (`GetZoneText`, `GetSubZoneText`, `GetMinimapZoneText`, `GetRealZoneText`) name the place where the player stands.

## What it must do

- [ ] The default zone, zone ID and subzone come from the client data at the start position: Goldshire in Elwynn Forest (Era, Anniversary, Mists), Sentinel Hill in Westfall (Forever), The Forgegrounds in Dornogal (Retail, PTR).
- [ ] Wrath starts in the Trade District of Stormwind City. Its `AreaTable` has no such area; the name is in `WMOAreaTable` 14392 (parent area 1519). That the player starts there is an authored choice.
- [ ] The original minimap caption shows the default subzone. `A_Admin.SetSubZone` replaces it.
- [ ] `A_Admin.SetZone` and `A_Admin.SetSubZone` with an `AreaTable` ID take the name and the parent zone from the client data. An unknown ID is an error.
- [ ] A new zone does not keep the old subzone.

## How it works

- A terrain file has 16 x 16 pieces of 33 yards, each with an `AreaTable` ID. `tools/gen_areas.py` writes the pieces of the file with the start position, and the ID, parent, subzone flag and name of all areas.
- INFERRED from the rows: `AreaTable.Flags_0` bit `0x40000000` marks a subzone. The zone is the first area without it, from the area up through its parents.
- PTR reads the parents and the terrain of Retail, with its own names.

## Known gaps

- Only the start file is in the data: a later move of the player does not change the texts.

## Implementation inventory

- `crates/sim-base/src/areas.rs`, `data/blizzard/areas/`, `tools/gen_areas.py`
- `src/lua_api/globals/zone_text.rs`, `src/lua_api/globals/admin_zone_economy.rs`

## Tests asserting this spec

- `crates/sim-base/src/areas_tests.rs`, `tests/zone_text.rs`, `tests/visible_ui_mastery_zone.rs::original_minimap_caption_updates_for_zone_and_subzone`
