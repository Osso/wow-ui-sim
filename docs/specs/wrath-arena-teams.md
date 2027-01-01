# Wrath arena teams

The player can be in one arena team of each size: 2, 3 and 5. Consumers: `PVPFrame.lua`, `UnitPopup.lua`, `StaticPopup.lua`, the team commands of `ChatFrame.lua` and the calendar.

## What it must do

- [ ] `GetArenaTeam(index)` returns the 22 values of `PVPFrame.lua:128`. The games and the rating of the player come from his roster row. Without a team it returns nil.
- [ ] `GetNumArenaTeamMembers(index, includeOffline)` and `GetArenaTeamRosterInfo(index, member)` give the roster. Rank 0 is the captain.
- [ ] `ArenaTeamRoster(index)` sends `ARENA_TEAM_ROSTER_UPDATE` without an argument when the player has the team. A changed team sends `ARENA_TEAM_UPDATE`, then `ARENA_TEAM_ROSTER_UPDATE` with a true argument, and the window asks again (INFERRED from `PVPFrame.lua:44-52`).
- [ ] `SortArenaTeamRoster(column)` sorts the roster that the client asked for last: names from A to Z, numbers from high to low (INFERRED). The selection stays on its member.
- [ ] Only the captain invites, removes, promotes and disbands. A captain with members cannot leave. Each command prints its `ERR_ARENA_TEAM_*` line (INFERRED).
- [ ] The registrar sells a charter for each size (23560, 23561, 23562; 80, 120 and 200 gold, `ItemSparse` of 3.4.3). The buyer needs level 80, has no team of that size, and carries one charter of a kind ([source](https://wowwiki-archive.fandom.com/wiki/Arena_team)).
- [ ] `HasFilledPetition` is 1 when a carried charter has the signatures: the buyer counts, so a charter for 2 needs one more player. `TurnInArenaPetition` then founds the team with the banner, rating 0 and the buyer as captain, and takes the charter.
- [ ] The use of a charter opens `PetitionFrame` with the team name, the buyer as captain and the signatures. The rename button changes the name of the team to found. A new signature prints `ERR_PETITION_SIGNED_S` and shows in the open window (INFERRED from `PetitionFrame.lua` and the strings).
- [ ] The player answers an invitation with `AcceptArenaTeam` or `DeclineArenaTeam`.

## Host inputs

`A_Admin.SetArenaTeam`, `A_Admin.OfferArenaTeamInvite` and `A_Admin.SignArenaCharter` ([guild inputs](../admin-api/guild.md)). By default the player has no team.

## Known gaps

- [ ] No other player signs by himself: `A_Admin.SignArenaCharter` supplies the signatures.
- [ ] No native evidence exists for 3.3.5 or 3.4.x (clean-room answer 658). The rules come from the stock windows, the strings and public wikis.

## Tests

`tests/wrath_pvp_window.rs`, `tests/wrath_world_trade/arena_registrar.rs`, `tests/wrath_legacy_lod_arena.rs`

## Implementation

`src/lua_api/globals/real/wrath_arena_teams/`
