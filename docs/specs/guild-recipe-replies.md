# Guild recipe replies

INFERRED Retail 12.1.5 behavior from the selected original `Blizzard_Professions/Blizzard_ProfessionsGuildMemberList.lua:42,78–79`. VERIFIED game publication in `data/project/secure-publication/retail-12-1-5-70688.csv:5342–5343`.

## What it must do

- [x] `GetGuildRecipeInfoPostQuery` projects the resolved skill line, recipe ID and member count for the last supplied query result.
- [x] `GetGuildRecipeMember` projects display name, full name, class file name, and online status by one-based index into that result.
- [x] An original `ProfessionsGuildListingMixin` replaces its spinner with the selected recipe's supplied members on receipt of `GUILD_RECIPE_KNOWN_BY_MEMBERS`.

## Implementation inventory

- `src/c_api/c_guild_info/recipes.rs` — query resolution and reply projection.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — supplied member rows and active reply key.

## Tests asserting this spec

- `tests/api_gaps_78_consumers.rs` — `guild_recipe_reply_projects_resolved_members`.

## Known gaps

- [ ] UNKNOWN native timing, missing-reply and out-of-range conventions.

## Out of scope

- Real guild server transport and async delivery; the host supplies the reply and event.
