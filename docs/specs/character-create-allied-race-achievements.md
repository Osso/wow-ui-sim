# Allied race achievement requirements

- INFERRED: On Retail, `A_Admin.SetAlliedRaceAchievementRequirements(raceID, json)` replaces the ordered localized string array for that race. `C_CharacterCreation.GetAlliedRaceAchievementRequirements(raceID)` returns a fresh ordered array, empty if no record is supplied. This does not confer eligibility; other profiles retain their prior producers.
- VERIFIED (source): Retail `Blizzard_CharacterCreate.toc:2–6` selects `Blizzard_CharacterCreate.lua:1161–1170`; the original race button appends each requirement to its post-tooltip for a disabled allied race locked by achievement.
- UNKNOWN: Native unlocking policy, text acquisition, order, lifetime, and absent result. No matching declaration in the pinned generated documentation.
