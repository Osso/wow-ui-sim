# Character creation class achievement requirements

## Contract

- INFERRED: Retail `C_CharacterCreation.GetClassAchievementRequirements(raceID, classID)` returns the ordered localized requirement strings supplied for that pair. No configured pair means an empty array, not an assertion about native entitlement. The result is independent of the returned arrays from other queries.
- VERIFIED (consumer source): `Blizzard_CharacterCreate.toc:2–6` selects `Blizzard_CharacterCreate.lua:951–1037`; `SetClass` appends each returned requirement to its locked-by-achievement tooltip.
- VERIFIED (selection source): Forever `Blizzard_CharacterCreate.toc:5–10` excludes the Mainline file on Camelot. The selected Camelot file does not call this query. Forever and other profiles retain the prior workaround.
- UNKNOWN: no matching declaration was located in the pinned generated API documentation. Native absent-key output, eligibility, text source and refresh lifecycle remain unknown. No achievement IDs or lock conditions are invented.
