# Character creation class eligibility rows

## Contract

- INFERRED: Retail `C_CharacterCreation.GetValidRacesForClass(classID)` returns an array of supplied eligible-race rows for that class. Each row projects `raceID`, `name`, `factionInternalName`, `isAlliedRace` and `isNeutralRace`. The host supplies these values, not an invented set of native eligible combinations.
- INFERRED: With no supplied rows for the class, return an empty array. The old workaround returned every available race even for a class explicitly disabled by race. No native eligibility default is established.
- VERIFIED (consumer source): Retail `Blizzard_CharacterCreate.toc:2–6` selects `Blizzard_CharacterCreate.lua:993–1015,1067–1076`. The original class tooltip groups and sorts eligible race names by faction; the hover path builds a map keyed by race ID.
- VERIFIED (selection source): Forever `Blizzard_CharacterCreate.toc:5–10` excludes the Mainline file on Camelot; the selected Camelot file does not call this query. Other profiles retain the prior compatibility behavior.
- UNKNOWN: no matching declaration was located in the pinned generated API documentation. Native full row shape, eligibility rules and refresh lifecycle remain unknown.
