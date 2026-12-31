# Current arena season

`GetCurrentArenaSeason()` reports the current season number supplied by the host.

## What it must do

- [ ] INFERRED: Every client accepts a nonnegative integer in `A_Admin.SetCurrentArenaSeason(season)`. Zero means no current season, preserving the original offline scenario.
- [ ] VERIFIED source selection: Retail `Blizzard_PVPUI_Mainline.toc:8–10` selects `Mainline/Blizzard_PVPUI.lua:1241–1256`, which distinguishes offseason and active season. PTR has the same call at line 1242.
- [ ] INFERRED: Wrath starts in season 8, the last one of 3.3.5. The stock `FrameXML/PVPFrame.lua:88` shows the off-season notice at zero.
- [ ] VERIFIED source selection: Mists `Cata/PVPFrame.lua:422` shows the conquest page only in a season.
- [ ] Mists, Era and Anniversary have no arena teams: `GetArenaTeam(id)` gives nil and `GetCurrentArenaSeasonUsesTeams()` false (INFERRED; VERIFIED names: both classic captures). So `/teamquit 2` and the other team commands of `Classic/SlashCommandsOverrides.lua` do nothing.
- [ ] VERIFIED source selection: Forever `Blizzard_UIPanels_Game.toc:213–214` selects `Camelot/PVPRankFrame.lua:95–104`, which displays the observed season and hides its label at zero.

The pinned generated declarations do not list this legacy name; the numeric return contract follows from the consumer comparisons and formatting.

## How it works

- [Host observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/lua_api/globals/real/arena_season.rs`: supplied season number.

## Tests asserting this spec

- `tests/api_gaps_48_consumers.rs::original_rated_pvp_conquest_state_tracks_current_season`
- `tests/classic_chat_mail_pvp.rs::the_battlemaster_window_shows_the_arena_reward_of_the_group` (Mists)
- `tests/classic_party_commands.rs::the_arena_team_commands_find_no_team`
- `tests/blizzard_token_ui_loads.rs::forever_pvp_rank_panel_displays_current_season`
- `tests/wrath_pvp_window.rs::the_window_shows_the_off_season_notice_without_a_season` (Wrath)

## Known gaps (current cycle)

- [ ] UNKNOWN: native source, season transition event and countdown relationship.

## Out of scope

- Season scheduling, calculating rewards, and PvP queue eligibility.
