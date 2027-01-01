# Members of a guild achievement

## What it must do

- [ ] `GetGuildAchievementMembers(achievementID)` asks once for the members of a guild achievement. The reply, also an empty one, sends `RECEIVED_ACHIEVEMENT_MEMBER_LIST(achievementID)`; the stock tooltip then shows "Earned by" and the names. An achievement of a player has no request (VERIFIED on Retail and Forever, clean room 657).
- [ ] `GetGuildAchievementMemberInfo` gives no value for an index without a member (VERIFIED, same answer).
- [ ] `A_Admin.SetGuildAchievementMembers(achievementID, name...)` supplies the list of the server, with the event. INFERRED default: each member of the guild roster earned a completed guild achievement.
- [ ] `QueryGuildRecipes()` of a guild member is answered with `GUILD_TRADESKILL_UPDATE` (INFERRED).
- [ ] Retail, PTR, Forever: `QueryGuildMembersForRecipe` with a supplied result sends `GUILD_RECIPE_KNOWN_BY_MEMBERS` after the call (VERIFIED event, same answer; the stock list waits for it).

## Implementation inventory

- `crates/sim-quests/src/lua_api/globals/missing_surface/achievement_info/guild_members.rs`
- `src/lua_api/globals/guild_probes.rs`
- `src/c_api/c_guild_info/recipes.rs`

## Tests asserting this spec

- `tests/c_achievement_info_probes.rs`, `tests/guild_probes.rs`, `tests/forever_pvp_and_guild_requests.rs`
