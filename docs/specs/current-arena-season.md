# Current arena season

`GetCurrentArenaSeason()` reports the current season number supplied by the host.

## What it must do

- [ ] INFERRED: Retail and Forever accept `currentArenaSeason` (nonnegative integer) in `A_Admin.SetGlobalObservations`. Zero means no current season, preserving the original offline scenario.
- [ ] VERIFIED source selection: Retail `Blizzard_PVPUI_Mainline.toc:8–10` selects `Mainline/Blizzard_PVPUI.lua:1241–1256`, which distinguishes offseason and active season. PTR has the same call at line 1242, but its Admin setter does not yet accept this input.
- [ ] VERIFIED source selection: Forever `Blizzard_UIPanels_Game.toc:213–214` selects `Camelot/PVPRankFrame.lua:95–104`, which displays the observed season and hides its label at zero.

The pinned generated declarations do not list this legacy name; the numeric return contract follows from the consumer comparisons and formatting.

## How it works

- [Host observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs`: observed season number.

## Tests asserting this spec

- `tests/api_gaps_48_consumers.rs::original_rated_pvp_conquest_state_tracks_current_season`
- `tests/blizzard_token_ui_loads.rs::forever_pvp_rank_panel_displays_current_season`

## Known gaps (current cycle)

- [ ] UNKNOWN: native source, season transition event and countdown relationship.

## Out of scope

- Season scheduling, calculating rewards, and PvP queue eligibility.
