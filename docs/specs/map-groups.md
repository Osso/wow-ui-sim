# Map groups

`C_Map.GetMapGroupID` and `C_Map.GetMapGroupMembersInfo` give the map-group membership of the client tables, or supplied membership, to the WorldMap floor-navigation consumer on every client but Wrath, which has no `C_Map`. See [map-group model](../../src/c_api/c_map.rs) for implementation details.

## What it must do

- [ ] Retail, PTR and Mists: return the `UiMapGroupMember` rows of the client. Era and Forever have no rows (VERIFIED in the local client files), and Anniversary reads the Era files. A supplied group wins.
- [x] Return a supplied group ID for a grouped UI map.
- [x] Return the supplied group members with `mapID`, `relativeHeightIndex`, and `name` for the WorldMap floor menu.
- [ ] Order members by ascending `relativeHeightIndex`, then by floor number (INFERRED; R88cy native evidence pending with aso).

## How it works

- [map-group model](../../src/c_api/c_map.rs)

## Implementation inventory

- `crates/sim-quests/src/c_api/c_map/groups.rs` — the two queries; `data/blizzard/ui_map_groups/*.tsv` — the rows, made with `tools/db2_csv.py` and `tools/gen_emotes_and_map_groups.py`.
- `src/c_api/c_map.rs` — registers the map-group APIs and `A_Admin.SetMapGroupMember`.
- `src/lua_api/state_types/collections.rs` — stores optional group identity and relative height on `MapData`.
- `crates/sim-base/src/lua_api/state/defaults/maps.rs` — initializes ungrouped map records.

## Tests asserting this spec

- `tests/blizzard_map_lane.rs` — asserts that the loaded WorldMap floor-navigation consumer builds distinct menus for two supplied groups.
- `tests/classic_map_data.rs` — supplied groups on Mists, Era and Anniversary; the floor menu of Fargodeep Mine on Mists.

## Known gaps (current cycle)

- [ ] Confirm unknown-group return behavior and relative-height ordering with native evidence requested as R88cy.

## Out of scope

- Wrath and non-WorldMap consumers.
