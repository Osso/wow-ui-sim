# Retail mentorship requirements

`C_PlayerMentorship` of Retail, PTR and Forever exposes the account policy read by the original New Player Guide and the active-player newcomer and standing results.

## What it must do

- [ ] `GetMentorLevelRequirement()` returns the supplied level, or one nil.
- [ ] `GetMentorRequirements()` returns the ordered required and optional achievement arrays and the optional completion count, in that order.
- [x] The default requirements come from the client tables; no server message takes part (VERIFIED, clean-room answer 678). Retail and PTR: the set with `What` 22 has one condition, 83160, with the achievement 978 and the content tuning 2145, whose lowest level is the highest one of the expansion (90); it has no modifier tree, so no optional achievements and the count 0.
- [x] Forever 70707 has no set with `What` 22 and no condition 83160, so it gives a nil level and `{}, {}, 0`. INFERRED: the stock guide window, which needs the first achievement, fails in the real client too (`GuideFrame.lua:96` formats the missing link). The window stays as it is. Tested here: with one supplied achievement of the client it opens without an error. Stock files open it only for a gossip with the texture kit `npe-guide` (`CustomGossipFrameBase.lua:20`).
- [ ] `IsActivePlayerConsideredNewcomer()` and `IsMentorRestricted()` read separate, supplied booleans. Neither computes current mentorship status.

**VERIFIED:** Retail `PlayerMentorshipDocumentation.lua:11,20,46,55` declares these shapes. `Blizzard_NewPlayerExperienceGuide/GuideFrame.lua:75,89,130` reads the criteria and standing independently; `Blizzard_ChatFrameBase/Mainline/ChatFrameUtilOverrides.lua:101,178` reads newcomer state.

- [x] On Retail and Forever, `GetMentorshipStatus(playerLocation)` resolves the addressed player. It projects a supplied status in the documented enum (None 0, Newcomer 1, Mentor 2). A resolved remote player may have a distinct supplied status; missing identities return None. **VERIFIED (R88h148, Retail 70688 and Forever 70707):** native resolution reads the addressed player's flags, prioritizes Mentor over Newcomer, and returns None on ordinary lookup misses; malformed argument behavior is UNKNOWN.

## How it works

**INFERRED:** `A_Admin.SetPlayerMentorship(json)` replaces the policy snapshot. It accepts `level`, `requiredAchievements`, `optionalAchievements`, `optionalCompletionCount`, `newcomer`, and `restricted`. It also accepts `status` for the local player and `remoteStatuses` keyed by player GUID on Retail and Forever; both default to None for unsupplied players. The supplied enum represents the effective native flag decision, not its upstream production. Missing values produce nil level, no optional achievement, zero count, not a newcomer, and restricted.

## Implementation inventory

- `src/c_api/c_player_mentorship.rs` — Retail publication and supplied snapshot.

## Tests asserting this spec

- `tests/blizzard_new_player_experience_guide_loads.rs` — the default achievement.
- `src/c_api/api_gaps_44_tests.rs` — requirements, ordering, and independent restrictions across distinct snapshots.

## Known gaps (current cycle)

- [ ] The standing and newcomer policy inputs.

## Out of scope

Guide enrollment and native status flag updates remain outside scope. Forever retains its existing mentor-criteria surface.
