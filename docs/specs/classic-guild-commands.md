# Guild commands of the older clients

Mists, Era and Anniversary `GuildInfoDocumentation.lua:47, 56, 310, 329`. Retail and Forever only record these [requests](guild-protected-requests.md).

## What it must do

- [ ] `C_GuildInfo.Demote(name)` moves a member one rank down. The player has one of the first two ranks, the member is below the player and not at the lowest rank. Letter case does not matter.
- [ ] `C_GuildInfo.SetLeader(name)` works only for the guild master: the member gets the first rank and the player the second one (INFERRED).
- [ ] `C_GuildInfo.SetNote(guid, note, isPublic)` writes the public note, or the officer note if the player can edit it.
- [ ] Each change fires one `GUILD_ROSTER_UPDATE(false)`. A command without an effect fires nothing.
- [ ] `C_GuildInfo.Disband()` works only for the guild master. The guild goes away as with `Leave`.
- [ ] `C_GuildInfo.Leave()` (all clients) removes the guild, its roster, its message and its club ID. `PLAYER_GUILD_UPDATE("player")` fires, then `GUILD_ROSTER_UPDATE(false)` (order INFERRED). A joined guild fires `PLAYER_GUILD_UPDATE("player")` too. The payload is VERIFIED (`GuildInfoDocumentation.lua`, `unitTarget`, not nilable).
- [ ] A joined guild (`A_Admin.JoinGuild`, `AcceptGuild`) has the player as its only roster row until `A_Admin.SetGuildRoster` supplies more; the member count stays the supplied one. INFERRED: an unknown rank name gives the lowest rank; `GUILD_ROSTER_UPDATE(false)` follows `PLAYER_GUILD_UPDATE`.
- [ ] A joined guild has ranks. Wrath has none before the first guild, so joining supplies the default ones (Guild Leader, Officer, Member; INFERRED) unless `A_Admin.SetGuildRanks` came first.
- [ ] `Leave` without a guild fires nothing. The host inputs `A_Admin.LeaveGuild` and `A_Admin.ClearGuild` are the same command.
- [ ] `C_GuildInfo.RemoveFromGuild(guid)` removes a member below the player (rank rule INFERRED).
- [ ] The functions below work as on Retail, over the same state and host inputs: `GetGuildRankOrder`, `MemberExistsByName`, `QueryGuildMemberRecipes`, `QueryGuildMembersForRecipe`, the rename requests and the news filters of `C_GuildInfo`; `GuildInfo`, `InGuildParty`, `IsInGuildGroup`, `GuildNewsSetSticky`, the [rewards](guild-rewards-list.md) and the charter purchase.
- [ ] `GetGuildPerkInfo(index)` returns name, spell and icon of a perk from `A_Admin.SetGuildPerks`. Mists gives the guild level of the perk as fourth value (`LevelUpDisplay.lua:450`).
- [ ] `C_AchievementInfo.AreGuildAchievementsEnabled()` starts `true` on Mists and `false` on Era and Anniversary (INFERRED: guild achievements came with 4.0). `A_Admin` sets it.
- [ ] `SortGuildRoster(column)` of the friends window orders the list by `name`, `rank`, `note` or `online`; a second call reverses it. The selection stays on its member. `level`, `class` and `zone` are equal for all members of the model, so they keep the order.
- [ ] `SetGuildRosterShowOffline(show)` stores the choice of the check box. The list has all members in both states (native effect UNKNOWN).
- [ ] `GetGuildRosterLastOnline(index)` returns years, months, days and hours of an offline member (`offlineHours` of `A_Admin.SetGuildRoster`; 365 and 30 days INFERRED).
- [ ] `ReplaceGuildMaster()` (all clients but Wrath) gives the player the first rank and the old guild master the second one (INFERRED), once, if `A_Admin.SetCanReplaceGuildMaster(true)` permits it.
- [ ] Without supplied perks, rewards or news the lists are empty.
- [ ] A tainted caller is refused (`protected_globals.rs`).

## Limits

- The members of the default guild have no GUID, so a note needs a supplied roster (`A_Admin.SetGuildRoster`).
- A refused command prints no system message.

## Implementation inventory

- `crates/sim-social/src/c_api/c_guild_info/roster_commands.rs`, `src/c_api/c_guild_info/recipes.rs`
- `crates/sim-social/src/lua_api/globals/real/legacy_guild_roster.rs`, `src/lua_api/globals/guild_verbs.rs`
- `src/lua_api/globals/guild_probes.rs`, `src/lua_api/globals/real/guild_rewards.rs`
- `src/c_api/guild_charter.rs`, `crates/sim-quests/src/c_api/guild_achievements.rs`

## Tests asserting this spec

- `tests/classic_guild_commands.rs`
