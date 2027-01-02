# Guild tabard

The emblem, the border and the background of the guild of the character.

## What it must do

- [ ] `A_Admin.SetGuildTabardDesign(emblem, emblemColor, border, borderColor, backgroundColor)` takes indices of the client tables `GuildTabardEmblem`, `GuildTabardBorder`, `GuildTabardBackground` and `GuildColor*`; an index without a row is an error. The design gives the results of `GetGuildLogoInfo`, `C_GuildInfo.GetGuildTabardInfo` and the two functions below. `SetGuildEmblem` removes the design.
- [ ] `GetGuildTabardFiles` gives the file IDs of the upper and lower half of the background, the emblem and the border (VERIFIED order: stock `Blizzard_GuildBankUI.lua`; VERIFIED IDs: client tables, tier 0, equal on Retail, Mists, Era and WoW Forever).
- [ ] `GetGuildTabardFileNames` exists on Wrath only and gives the names of the same files. INFERRED from the background name in stock 3.3.5 `Blizzard_GuildBankUI.lua:680`: `Emblem_SS_CC_TU_U` and `Border_SS_CC_TU_U`.
- [ ] INFERRED: a guild without a design gives no file; the stock bank then shows background 49.
- [ ] The guild of the shipped character has a design. Its choice has no native source.

## Implementation inventory

- `src/lua_api/globals/real/guild_tabard.rs`, `crates/sim-social/src/lua_api/globals/real/guild_logo.rs`
- `data/blizzard/guild_tabard.tsv` from `tools/gen_guild_tabard.py`

## Tests asserting this spec

- `tests/guild_tabard.rs`

## Known gaps (current cycle)

- [ ] The Wrath emblem and border names are not checked against the archive of the client.
