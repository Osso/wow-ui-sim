# Event payloads and delivery

Small contracts for events that the simulator sends from its own inputs.

## What it must do

### ACHIEVEMENT_EARNED

- [ ] Send `achievementID, alreadyEarned`, except on Wrath. VERIFIED: `AchievementInfoDocumentation.lua` declares both on the six documented clients.
- [ ] A first earn sends `false`. The Forever input `A_Admin.SetAchievementEarned(id, true)` sends `true` for an achievement that is already earned. INFERRED: the values; Retail names the argument `alreadyEarnedOnAccount` in its alert code.
- [ ] Wrath sends only the ID. VERIFIED: `FrameXML/AlertFrames.lua:9-16` reads only the ID.

## Implementation inventory

- `src/lua_api/globals/admin_collections.rs`: achievement inputs and their event.

## Tests asserting this spec

- `tests/achievements_api.rs`: `test_earn_achievement_sets_earned_and_fires_event`, `test_earn_achievement_does_not_fire_duplicate_event`, `repeated_achievement_input_reports_already_earned` (Forever).
