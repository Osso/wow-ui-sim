# Guild commands of the older clients

Mists, Era and Anniversary `GuildInfoDocumentation.lua:47, 56, 310, 329`. Retail and Forever only record these [requests](guild-protected-requests.md).

## What it must do

- [ ] `C_GuildInfo.Demote(name)` moves a member one rank down. The player has one of the first two ranks, the member is below the player and not at the lowest rank. Letter case does not matter.
- [ ] `C_GuildInfo.SetLeader(name)` works only for the guild master: the member gets the first rank and the player the second one (INFERRED).
- [ ] `C_GuildInfo.SetNote(guid, note, isPublic)` writes the public note, or the officer note if the player can edit it.
- [ ] Each change fires one `GUILD_ROSTER_UPDATE(false)`. A command without an effect fires nothing.
- [ ] `C_GuildInfo.Disband()` works only for the guild master. The guild goes away as with `Leave`, and `PLAYER_GUILD_UPDATE("player")` fires.
- [ ] A tainted caller is refused (`protected_globals.rs`).

## Limits

- The members of the default guild have no GUID, so a note needs a supplied roster (`A_Admin.SetGuildRoster`).
- A refused command prints no system message.

## Implementation inventory

- `src/c_api/c_guild_info/roster_commands.rs`

## Tests asserting this spec

- `tests/classic_guild_commands.rs`
