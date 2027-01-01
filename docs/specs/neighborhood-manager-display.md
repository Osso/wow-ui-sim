# Neighborhood manager display

`C_HousingNeighborhood.IsNeighborhoodManager` reads the current player's supplied neighborhood-management authority. VERIFIED: Retail and Forever `HousingNeighborhoodUIDocumentation.lua:165` declare the query. Retail `Blizzard_HousingBulletinBoard.toc:3–10` selects the original board, whose `Blizzard_HousingBulletinBoard.lua:293–303` gates the invite control on the charter owner type and this query.

## What it must do

- [ ] INFERRED: return one Boolean from the current observation; false before supply. VERIFIED (R88h162, Retail 70688 and Forever 70707): the native getter can return false when an internal lookup has no object.
- [ ] INFERRED: `A_Admin.SetHousingNeighborhoodManager` replaces the observation without changing the current neighborhood or granting server authority.
- [ ] The selected charter roster displays or hides its invite button when its original neighborhood-information event arrives with the respective observation.

## How it works

- [UI consumer-selection evidence](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `crates/sim-housing/src/c_api/c_housing/presentation.rs` — query and host input.
- `src/lua_api/state/support_types.rs` — housing observation.
- `src/c_api/c_housing/neighborhood_roster.rs` — accepted roster actions on the current player also change the observation ([contract](housing-service-and-editor-input.md)).

## Tests asserting this spec

- `tests/visible_ui_defects.rs::bulletin_board_invite_button_tracks_neighborhood_manager`

## Known gaps (current cycle)

- [ ] UNKNOWN: exact native ownership/management permission derivation and lifetime.

## Out of scope

Server permissions, invitation transmission and Forever housing-panel selection (standard-only TOC).
