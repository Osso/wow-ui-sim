# Character creation race blocks

## Contract

- INFERRED: Retail and WoW Forever expose `C_CharacterCreation.GetBlockedRaces()` as an array of supplied race-block records. Each record has `raceID` and an opaque non-nil `blockReason`. The simulator accepts supplied reason text; it does not assign native reason codes.
- INFERRED: No supplied blocks means an empty array. Replacing the host map replaces the next published list; callers cannot change the map through returned tables.
- VERIFIED (consumer source): Retail `Blizzard_CharacterCreate.toc:2–6` selects `Blizzard_CharacterCreate.lua:1622–1632,1767–1771`. Forever `Blizzard_CharacterCreate.toc:2–10` selects `Camelot/Blizzard_CharacterCreate.lua:1758–1768,1927–1931`. The original race validity check rejects each listed race.
- UNKNOWN: no matching declaration was located in either pinned `Blizzard_APIDocumentationGenerated`; native reason type, codes, ordering and refresh lifecycle are not established. Other profiles retain their prior compatibility behavior.
