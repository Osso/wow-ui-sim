# Retail mentorship requirements

`C_PlayerMentorship` exposes the account policy read by the original New Player Guide and the active-player newcomer and standing results. The policy's native upstream inputs are UNKNOWN (R88h136).

## What it must do

- [ ] `GetMentorLevelRequirement()` returns the supplied level, or one nil.
- [ ] `GetMentorRequirements()` returns the ordered required and optional achievement arrays and the optional completion count, in that order.
- [ ] `IsActivePlayerConsideredNewcomer()` and `IsMentorRestricted()` read separate, supplied booleans. Neither computes current mentorship status.

**VERIFIED:** Retail `PlayerMentorshipDocumentation.lua:11,20,46,55` declares these shapes. `Blizzard_NewPlayerExperienceGuide/GuideFrame.lua:75,89,130` reads the criteria and standing independently; `Blizzard_ChatFrameBase/Mainline/ChatFrameUtilOverrides.lua:101,178` reads newcomer state.

## How it works

**INFERRED:** `A_Admin.SetPlayerMentorship(json)` replaces the policy snapshot. It accepts `level`, `requiredAchievements`, `optionalAchievements`, `optionalCompletionCount`, `newcomer`, and `restricted`. Missing values produce nil level, empty ID arrays, zero count, not a newcomer, and restricted. A Guide scenario must supply the first required achievement that the guide reads. These defaults are not claims about live accounts.

## Implementation inventory

- `src/c_api/c_player_mentorship.rs` — Retail publication and supplied snapshot.

## Tests asserting this spec

- `src/c_api/api_gaps_44_tests.rs` — requirements, ordering, and independent restrictions across distinct snapshots.

## Known gaps (current cycle)

- [ ] Native criterion values and the standing/newcomer policy inputs.

## Out of scope

Current mentorship status and guide enrollment are separate from these queries. Forever retains its existing surface.
