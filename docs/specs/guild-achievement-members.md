# Members of a guild achievement

## What it must do

- [ ] `GetGuildAchievementMembers(achievementID)` asks for the members. A list with names is answered with `RECEIVED_ACHIEVEMENT_MEMBER_LIST(achievementID)`; the stock tooltip then shows "Earned by" and the names. INFERRED: an empty list has no event.
- [ ] `A_Admin.SetGuildAchievementMembers(achievementID, name...)` supplies the list. INFERRED default: each member of the guild roster earned a completed guild achievement.
- [ ] `QueryGuildRecipes()` of a guild member is answered with `GUILD_TRADESKILL_UPDATE` (INFERRED).

## Implementation inventory

- `src/lua_api/globals/missing_surface/achievement_info/guild_members.rs`
- `src/lua_api/globals/guild_probes.rs`

## Tests asserting this spec

- `tests/c_achievement_info_probes.rs`, `tests/guild_probes.rs`
